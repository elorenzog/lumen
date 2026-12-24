import fs from 'node:fs'
import path from 'node:path'
import {createHash} from 'node:crypto'
const id=s=>createHash('sha256').update('lumen.gpui.'+s).digest('hex').slice(0,32)
const guid=s=>id(s).replace(/(.{8})(.{4})(.{4})(.{4})(.{12})/,'$1-$2-$3-$4-$5')
const files={
 'LUMEN-GPUI.exe':'target/release/lumen-app.exe',
 'LUMEN.ico':'src-tauri/icons/icon.ico'
}
for(const p of ['resources/rv1909.json','resources/bll.json','docs/assets/lumen-base-screen.png','docs/FUENTES_Y_TRADUCCIONES.md','src-tauri/icons/128x128.png','README.md'])files[p]=p
function walk(dir){
 for(const f of fs.readdirSync(dir,{withFileTypes:true})){
 const p=dir+'/'+f.name
 if(f.isDirectory())walk(p)
 else if(p.includes('/vlc/')||/^ff(mpeg|probe)/.test(f.name))files[p.slice(10)]=p
 }
}
walk('src-tauri/tools')
const xml=s=>s.replaceAll('&','&amp;').replaceAll('"','&quot;')
const refs=[]
function tree(prefix){
 let body='',dirs=new Set()
 for(const [dest,src] of Object.entries(files)){
 if(!dest.startsWith(prefix))continue
 const suffix=dest.slice(prefix.length)
 if(suffix.includes('/')){dirs.add(suffix.split('/')[0]);continue}
 if(!fs.existsSync(src))throw Error(src)
 const key=id(dest)
 refs.push('<ComponentRef Id="C'+key+'"/>')
 body+='<Component Id="C'+key+'" Guid="'+guid(dest)+'" Win64="yes"><File Id="F'+key+'" Name="'+xml(suffix)+'" Source="'+xml(path.resolve(src))+'" KeyPath="yes"/></Component>\n'
 }
 for(const dir of dirs)body+='<Directory Id="D'+id(prefix+dir)+'" Name="'+xml(dir)+'">'+tree(prefix+dir+'/')+'</Directory>\n'
 return body
}
const version=fs.readFileSync('crates/app/Cargo.toml','utf8').match(/^version = "(\d+\.\d+\.\d+)"$/m)?.[1]
if(!version)throw Error('Se requiere una versión estable para el MSI')
const content=tree('')
fs.writeFileSync('target/lumen.wxs',`<?xml version="1.0" encoding="utf-8"?>
<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">
<Product Id="*" Name="LUMEN GPUI" Version="${version}" Manufacturer="LUMEN" Language="3082" UpgradeCode="4BC66E50-117F-4B50-B380-CDAEA3398CB7">
<Package InstallerVersion="500" Compressed="yes" InstallScope="perUser" InstallPrivileges="limited"/>
<MajorUpgrade AllowSameVersionUpgrades="yes" DowngradeErrorMessage="Ya hay una versión más reciente de LUMEN."/>
<MediaTemplate EmbedCab="yes" CompressionLevel="medium"/>
<Icon Id="LumenIcon.ico" SourceFile="src-tauri/icons/icon.ico"/>
<Property Id="ARPPRODUCTICON" Value="LumenIcon.ico"/>
<UIRef Id="WixUI_Minimal"/><WixVariable Id="WixUILicenseRtf" Value="scripts/avisos.rtf"/>
<Directory Id="TARGETDIR" Name="SourceDir">
<Directory Id="LocalAppDataFolder"><Directory Id="LocalPrograms" Name="Programs"><Directory Id="INSTALLDIR" Name="LUMEN-GPUI">${content}</Directory></Directory></Directory>
<Directory Id="ProgramMenuFolder"><Directory Id="Menu" Name="LUMEN GPUI">
<Component Id="Links" Guid="00DB940D-7F43-45AB-9665-DCA20C6D2D4B">
<Shortcut Id="StartLumen" Name="LUMEN GPUI" Target="[INSTALLDIR]LUMEN-GPUI.exe" WorkingDirectory="INSTALLDIR" Icon="LumenIcon.ico"/>
<Shortcut Id="Simulate" Name="Ensayo de proyección" Target="[INSTALLDIR]LUMEN-GPUI.exe" Arguments="--simulate" WorkingDirectory="INSTALLDIR" Icon="LumenIcon.ico"/>
<RemoveFolder Id="RemoveMenu" On="uninstall"/>
<RegistryValue Root="HKCU" Key="Software\\LumenGPUI" Name="Installed" Type="integer" Value="1" KeyPath="yes"/>
</Component></Directory></Directory></Directory>
<Feature Id="Complete" Title="LUMEN" Level="1"><ComponentRef Id="Links"/>${refs.join('')}</Feature>
</Product></Wix>`)
fs.writeFileSync('target/manifest.json',JSON.stringify(files))
