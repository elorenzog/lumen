import fs from 'node:fs'
import path from 'node:path'
import {createHash} from 'node:crypto'
const files=JSON.parse(fs.readFileSync('target/manifest.json','utf8'))
const id=s=>createHash('sha256').update('lumen.gpui.'+s).digest('hex').slice(0,32)
const folder='target/msi-check/File'
const dest='target/msi-preview'
const keys=Object.keys(files)
if(fs.readdirSync(folder).length!==keys.length)throw Error('Cantidad de archivos distinta')
for(const key of keys){
 const source=path.join(folder,'F'+id(key))
 if(!fs.readFileSync(source).equals(fs.readFileSync(files[key])))throw Error(key)
 const output=path.join(dest,key)
 fs.mkdirSync(path.dirname(output),{recursive:true})
 fs.copyFileSync(source,output)
}
fs.mkdirSync(dest+'/.lumen-local',{recursive:true})
console.log(keys.length+' archivos verificados byte por byte')
