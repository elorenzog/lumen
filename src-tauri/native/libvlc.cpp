// LUMEN LibVLC projection helper.
//
// Opens an MKV with LibVLC and renders it into a native host window that is
// layered over the projection webview, so LUMEN keeps ownership of the fade
// to transparency, the blackout and the pause.
//
// Protocol, matching the other native helpers:
//   argv: <owner HWND> <audio track> <track count> <file path>
//   stdin:  "<seconds> <volume> <playing> <dark>\n" per state change
//   stdout: "READY" once the file is open and the track is selected,
//           "ENDED" when the media finishes
#include <windows.h>
#include <windowsx.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <string>
#include <thread>
#include <chrono>

namespace {

struct LibVlcApi {
    HMODULE module = nullptr;
    void* (*new_instance)(int, const char* const*) = nullptr;
    void (*release_instance)(void*) = nullptr;
    void* (*media_new_path)(void*, const char*) = nullptr;
    void (*media_release)(void*) = nullptr;
    void* (*player_new_from_media)(void*) = nullptr;
    void (*player_release)(void*) = nullptr;
    int (*player_play)(void*) = nullptr;
    void (*player_stop)(void*) = nullptr;
    void (*player_set_pause)(void*, int) = nullptr;
    int (*player_is_playing)(void*) = nullptr;
    long long (*player_get_time)(void*) = nullptr;
    long long (*player_get_length)(void*) = nullptr;
    void (*player_set_time)(void*, long long) = nullptr;
    int (*audio_get_track_count)(void*) = nullptr;
    int (*audio_get_track)(void*) = nullptr;
    int (*audio_set_track)(void*, int) = nullptr;
    int (*audio_set_volume)(void*, int) = nullptr;
    int (*player_set_hwnd)(void*, void*) = nullptr;
    void (*media_player_set_pause)(void*, int) = nullptr;

    bool load(const wchar_t* path) {
        module = LoadLibraryW(path);
        if (!module) return false;
        auto get = [&](const char* name) { return GetProcAddress(module, name); };
        new_instance = reinterpret_cast<decltype(new_instance)>(get("libvlc_new"));
        release_instance = reinterpret_cast<decltype(release_instance)>(get("libvlc_release"));
        media_new_path = reinterpret_cast<decltype(media_new_path)>(get("libvlc_media_new_path"));
        media_release = reinterpret_cast<decltype(media_release)>(get("libvlc_media_release"));
        player_new_from_media = reinterpret_cast<decltype(player_new_from_media)>(get("libvlc_media_player_new_from_media"));
        player_release = reinterpret_cast<decltype(player_release)>(get("libvlc_media_player_release"));
        player_play = reinterpret_cast<decltype(player_play)>(get("libvlc_media_player_play"));
        player_stop = reinterpret_cast<decltype(player_stop)>(get("libvlc_media_player_stop"));
        player_is_playing = reinterpret_cast<decltype(player_is_playing)>(get("libvlc_media_player_is_playing"));
        player_get_time = reinterpret_cast<decltype(player_get_time)>(get("libvlc_media_player_get_time"));
        player_get_length = reinterpret_cast<decltype(player_get_length)>(get("libvlc_media_player_get_length"));
        player_set_time = reinterpret_cast<decltype(player_set_time)>(get("libvlc_media_player_set_time"));
        audio_get_track_count = reinterpret_cast<decltype(audio_get_track_count)>(get("libvlc_audio_get_track_count"));
        audio_get_track = reinterpret_cast<decltype(audio_get_track)>(get("libvlc_audio_get_track"));
        audio_set_track = reinterpret_cast<decltype(audio_set_track)>(get("libvlc_audio_set_track"));
        audio_set_volume = reinterpret_cast<decltype(audio_set_volume)>(get("libvlc_audio_set_volume"));
        player_set_hwnd = reinterpret_cast<decltype(player_set_hwnd)>(get("libvlc_media_player_set_hwnd"));
        media_player_set_pause = reinterpret_cast<decltype(media_player_set_pause)>(get("libvlc_media_player_set_pause"));
        return new_instance && media_new_path && player_new_from_media && player_play
            && player_set_hwnd && audio_get_track_count && audio_set_track;
    }
};

void send(const char* event) {
    std::puts(event);
    std::fflush(stdout);
}

// Reports the real playback position so the operator clock follows the
// native playback instead of the other way around.
void send_position(long long milliseconds) {
    std::printf("POSITION %lld\n", milliseconds);
    std::fflush(stdout);
}

// The host window LUMEN fades: layered, transparent-capable and click-through.
constexpr wchar_t kHostClass[] = L"LumenLibVlcProjection";
UINT_PTR g_fadeTimer = 1;

struct HostState {
    UINT alpha = 0;      // 0 = transparent, 255 = opaque
    UINT target = 0;     // where the fade is heading
    bool visible = false;
};

HostState g_host;
HWND g_hostWindow = nullptr;

LRESULT CALLBACK HostProc(HWND window, UINT message, WPARAM wparam, LPARAM lparam) {
    if (message == WM_TIMER) {
        if (g_hostWindow) {
            // Step the alpha toward the target so the fade is a transition and
            // not a jump, which is what LUMEN's fade to the desktop needs.
            if (g_host.alpha < g_host.target) {
                g_host.alpha = (std::min)(g_host.target, g_host.alpha + 16);
            } else if (g_host.alpha > g_host.target) {
                g_host.alpha = (std::max)(g_host.target, g_host.alpha - 16);
            }
            SetLayeredWindowAttributes(g_hostWindow, 0, g_host.alpha, LWA_ALPHA);
        }
        return 0;
    }
    if (message == WM_NCHITTEST) return HTTRANSPARENT;
    return DefWindowProcW(window, message, wparam, lparam);
}

} // namespace

int wmain(int argc, wchar_t** argv) {
    if (argc < 5) return 2;
    const auto owner = reinterpret_cast<HWND>(std::stoull(argv[1], nullptr, 10));
    const int track = std::stoi(argv[2]);
    const int trackCount = std::stoi(argv[3]);
    const std::wstring file = argv[4];
    if (!IsWindow(owner) || track < 1 || track > trackCount) {
        std::fprintf(stderr, "LUMEN_VLC the projection window %llu is not usable\n",
            (unsigned long long)(ULONG_PTR)owner);
        return 2;
    }

    // The runtime is given through the environment so the helper stays free of
    // a hard-coded install path.
    const wchar_t* runtime = _wgetenv(L"LUMEN_LIBVLC");
    if (!runtime) {
        std::fprintf(stderr, "LUMEN_VLC LUMEN_LIBVLC is not set\n");
        return 2;
    }

    LibVlcApi api;
    if (!api.load(runtime)) {
        // The runtime depends on its own directory and on the plugin folder,
        // so the search path is extended before the second attempt.
        const std::wstring path(runtime);
        const auto separator = path.find_last_of(L"\\/");
        const std::wstring folder = separator == std::wstring::npos ? L"" : path.substr(0, separator);
        if (!folder.empty()) {
            SetDllDirectoryW(folder.c_str());
            SetCurrentDirectoryW(folder.c_str());
        }
        if (!api.load(runtime)) {
            std::fprintf(stderr, "LUMEN_VLC the LibVLC runtime did not load from %ls\n", runtime);
            return 3;
        }
    }

    // The host window is owned by the projection webview so it stays above it
    // and disappears with it.
    WNDCLASSEXW hostClass{};
    hostClass.cbSize = sizeof(hostClass);
    hostClass.lpfnWndProc = HostProc;
    hostClass.hInstance = GetModuleHandleW(nullptr);
    hostClass.lpszClassName = kHostClass;
    if (!RegisterClassExW(&hostClass)) return 2;

    RECT ownerRect{};
    if (!GetWindowRect(owner, &ownerRect)) return 2;
    const int width = ownerRect.right - ownerRect.left;
    const int height = ownerRect.bottom - ownerRect.top;

    g_hostWindow = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
        kHostClass, L"LUMEN - LibVLC", WS_POPUP,
        ownerRect.left, ownerRect.top, width, height,
        nullptr, nullptr, hostClass.hInstance, nullptr);
    if (!g_hostWindow) return 2;
    g_host.alpha = 0;
    SetLayeredWindowAttributes(g_hostWindow, 0, 0, LWA_ALPHA);
    SetTimer(g_hostWindow, g_fadeTimer, 16, nullptr);
    // The host is shown straight away so the video output has a window to
    // paint into; it stays fully transparent until the projection starts.
    ShowWindow(g_hostWindow, SW_SHOWNOACTIVATE);
    SetWindowPos(g_hostWindow, HWND_TOPMOST, ownerRect.left, ownerRect.top,
        width, height, SWP_SHOWWINDOW | SWP_NOACTIVATE);

    // The GDI vout honours the layered alpha that drives the fade.
    const char* vlcArgs[] = {
        "--vout", "wingdi",
        "--no-xlib",
        "--no-video-title-show",
    };
    void* instance = api.new_instance(4, vlcArgs);
    if (!instance) return 3;

    int wide = WideCharToMultiByte(CP_UTF8, 0, file.c_str(), -1, nullptr, 0, nullptr, nullptr);
    std::string narrow(wide, '\0');
    WideCharToMultiByte(CP_UTF8, 0, file.c_str(), -1, narrow.data(), wide, nullptr, nullptr);

    void* media = api.media_new_path(instance, narrow.c_str());
    if (!media) { api.release_instance(instance); return 3; }
    void* player = api.player_new_from_media(media);
    if (!player) { api.media_release(media); api.release_instance(instance); return 3; }

    if (api.player_set_hwnd(player, g_hostWindow) != 0) {
        api.player_release(player); api.media_release(media); api.release_instance(instance); return 3;
    }
    if (api.player_play(player) != 0) {
        api.player_release(player); api.media_release(media); api.release_instance(instance); return 3;
    }

    // Wait for the track list and the first decoded frame.
    int available = 0;
    for (int attempt = 0; attempt < 200 && available == 0; ++attempt) {
        std::this_thread::sleep_for(std::chrono::milliseconds(50));
        available = api.audio_get_track_count(player);
    }
    if (available == 0) {
        api.player_stop(player); api.player_release(player);
        api.media_release(media); api.release_instance(instance); return 3;
    }
    // LibVLC counts a disabling slot at -1, so slot N is the Nth audio stream.
    if (api.audio_set_track(player, track) != 0 || api.audio_get_track(player) != track) {
        api.player_stop(player); api.player_release(player);
        api.media_release(media); api.release_instance(instance); return 3;
    }
    // Wait until the decoder is actually producing frames, so the first
    // visible frame is ready when LUMEN starts the projection. A bundled
    // runtime scans its plugins on first use, so this can take a few seconds;
    // the message pump is needed for the video output to come up.
    for (int attempt = 0; attempt < 500 && api.player_get_time(player) <= 0; ++attempt) {
        MSG message{};
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        std::this_thread::sleep_for(std::chrono::milliseconds(20));
    }
    if (api.player_get_time(player) <= 0) {
        api.player_stop(player); api.player_release(player);
        api.media_release(media); api.release_instance(instance); return 3;
    }

    send("READY");

    const auto input = GetStdHandle(STD_INPUT_HANDLE);
    std::string buffer;
    bool shown = false;
    bool paused = true;
    int lastVolume = -1;
    long long lastPosition = -1;
    long long lastReported = -1;
    int stoppedSince = 0;

    while (IsWindow(owner)) {
        // The host window is a real Win32 window, so its timer needs the
        // message queue to be pumped for the fade to advance.
        MSG message{};
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        RECT current{};        if (!GetWindowRect(owner, &current)) break;
        if (current.left != ownerRect.left || current.top != ownerRect.top
            || current.right != ownerRect.right || current.bottom != ownerRect.bottom) {
            SetWindowPos(g_hostWindow, nullptr, current.left, current.top,
                current.right - current.left, current.bottom - current.top,
                SWP_NOACTIVATE | SWP_NOZORDER);
            ownerRect = current;
        }

        DWORD availableBytes = 0;
        if (!PeekNamedPipe(input, nullptr, 0, nullptr, &availableBytes, nullptr)) break;
        if (availableBytes) {
            char bytes[4096];
            DWORD read = 0;
            if (!ReadFile(input, bytes, availableBytes < sizeof(bytes) ? availableBytes : DWORD(sizeof(bytes)), &read, nullptr)) break;
            buffer.append(bytes, read);
            if (buffer.size() > 8192) break;
        }
        for (auto newline = buffer.find('\n'); newline != std::string::npos; newline = buffer.find('\n')) {
            const auto line = buffer.substr(0, newline);
            buffer.erase(0, newline + 1);
            double seconds = 0, volume = 0;
            int playing = 0, dark = 0;
            if (line.empty()) continue;
            if (sscanf_s(line.c_str(), "%lf %lf %d %d", &seconds, &volume, &playing, &dark) != 4
                || !std::isfinite(seconds) || seconds < 0 || !std::isfinite(volume)
                || volume < 0 || volume > 1) {
                break;
            }
            const long long target = static_cast<long long>(seconds * 1000.0);
            const long long currentTime = api.player_get_time(player);
            // The position comes from the operator clock, which follows the
            // position this helper reports. A seek is only issued when the
            // difference is large, so the small difference that the report
            // loop produces never moves the playback.
            if (target > 0 && (lastPosition < 0 || std::llabs(currentTime - target) > 1500)) {
                api.player_set_time(player, target);
            }
            lastPosition = target;
            const int level = static_cast<int>(std::lround(volume * 100.0));
            if (level != lastVolume) {
                api.audio_set_volume(player, level);
                lastVolume = level;
            }
            // Blackout hides the video completely; otherwise the fade drives it.
            g_host.target = dark ? 0 : 255;
            if (!shown) {
                shown = true;
                g_host.visible = true;
                SetWindowPos(g_hostWindow, HWND_TOPMOST, ownerRect.left, ownerRect.top,
                    ownerRect.right - ownerRect.left, ownerRect.bottom - ownerRect.top,
                    SWP_SHOWWINDOW | SWP_NOACTIVATE);
                ShowWindow(g_hostWindow, SW_SHOWNOACTIVATE);
            }
            const bool nextPaused = !(playing && !dark);
            if (paused != nextPaused) {
                paused = nextPaused;
                api.media_player_set_pause(player, paused ? 1 : 0);
            }
        }

        // The media end is detected against the real length of the file. The
        // player stops a fraction of a second before the nominal length, so
        // the threshold has to allow for that. A player that stays stopped for
        // a while also means the media ended, but only when it was not just
        // resumed, because the player needs a moment to start again.
        const long long length = api.player_get_length ? api.player_get_length(player) : 0;
        const long long position = api.player_get_time(player);
        const bool stopped = api.player_is_playing(player) == 0;
        // An intentional pause keeps the player stopped, so it does not count
        // as the end of the media.
        if (stopped && !paused) {
            stoppedSince += 8;
        } else {
            stoppedSince = 0;
        }
        if (length > 0 && (position >= length - 1000 || (stoppedSince > 500 && position > 0))) {
            send("ENDED");
            break;
        }
        // The position is reported on its own so the operator clock follows the
        // real playback, which the webview route gets from the video element.
        if (std::llabs(position - lastReported) >= 200) {
            lastReported = position;
            send_position(position);
        }
        Sleep(8);
    }

    // Fade out to the desktop instead of cutting, and leave nothing on screen.
    if (shown) {
        g_host.target = 0;
        for (int step = 0; step < 40 && g_host.alpha > 0 && IsWindow(owner); ++step) {
            MSG message{};
            while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            std::this_thread::sleep_for(std::chrono::milliseconds(8));
        }
    }
    g_host.alpha = 0;
    if (g_hostWindow) {
        SetLayeredWindowAttributes(g_hostWindow, 0, 0, LWA_ALPHA);
    }
    api.player_stop(player);
    api.player_release(player);
    api.media_release(media);
    api.release_instance(instance);
    if (g_hostWindow) {
        KillTimer(g_hostWindow, g_fadeTimer);
        DestroyWindow(g_hostWindow);
    }
    return 0;
}
