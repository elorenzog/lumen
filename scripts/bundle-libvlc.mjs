import { cp, mkdir, stat, access } from 'node:fs/promises';
import path from 'node:path';

const exists = async (file) => {
  try {
    await access(file);
    return true;
  } catch {
    return false;
  }
};

const candidates = () => {
  const roots = [
    process.env.LUMEN_VLC_DIR,
    process.env.ProgramFiles,
    process.env['ProgramFiles(x86)'],
  ].filter(Boolean);
  return [
    ...roots.map((root) => path.join(root, 'VideoLAN', 'VLC')),
    ...roots.map((root) => path.join(root, 'VLC')),
  ];
};

/**
 * Copy the LibVLC runtime and its plugin tree next to the other native tools.
 * The installer picks them up through the `tools/` bundle in tauri.conf.json,
 * so LUMEN does not depend on VLC being installed by the user.
 */
export async function bundleLibVLC() {
  if (process.platform !== 'win32') {
    console.log('LibVLC no se empaqueta fuera de Windows.');
    return false;
  }
  const source = (await Promise.all(candidates().map(async (folder) => {
    const dll = path.join(folder, 'libvlc.dll');
    const plugins = path.join(folder, 'plugins');
    return (await exists(dll)) && (await exists(plugins)) ? folder : undefined;
  }))).find(Boolean);
  if (!source) {
    console.warn('No se encontró la instalación de VLC; se usará la que tenga el usuario. Define LUMEN_VLC_DIR para empaquetarla.');
    return false;
  }
  const target = path.resolve('src-tauri/tools/vlc');
  await mkdir(target, { recursive: true });
  const dll = path.join(source, 'libvlc.dll');
  const targetDll = path.join(target, 'libvlc.dll');
  const targetCore = path.join(target, 'libvlccore.dll');
  const targetPlugins = path.join(target, 'plugins', 'plugins.dat');
  let current;
  try {
    current = await stat(targetDll);
  } catch (error) {
    if (!(error instanceof Error && 'code' in error && error.code === 'ENOENT')) throw error;
  }
  if (current?.size === (await stat(dll)).size && await exists(targetCore) && await exists(targetPlugins)) {
    console.log('El runtime de LibVLC ya está preparado.');
    return true;
  }
  for (const file of ['libvlc.dll', 'libvlccore.dll', 'COPYING.txt', 'AUTHORS.txt', 'THANKS.txt']) {
    const from = path.join(source, file);
    if (await exists(from)) await cp(from, path.join(target, file));
  }
  await cp(path.join(source, 'plugins'), path.join(target, 'plugins'), { recursive: true });
  console.log('Runtime de LibVLC preparado para el instalador.');
  return true;
}

if (process.argv[1] && import.meta.url.endsWith(path.basename(process.argv[1]))) {
  await bundleLibVLC();
}
