'use strict'
const $ = id => document.getElementById(id)
const text = (id,value) => {
  if ($(id).textContent !== value) $(id).textContent = value
}
const clock = ms => Math.floor(ms/60000)+':'+String(Math.floor(ms/1000)%60).padStart(2,'0')
const fold = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase()
let pin='', session=0, state, catalog, prepared, number, draft, busy=false, edit=0, polling=false
function logout(){
  session++
  pin=''
  $('pin').value=''
  $('pair').hidden=false
  $('desk').hidden=true
  $('connection').classList.remove('online')
  text('connection','Sin vincular')
  text('notice','')
  state=catalog=prepared=number=draft=null
  for(const id of ['preview','results','position','song']) $(id).hidden=true
  for(const id of ['queue','songList','results','translation','book','display']) $(id).replaceChildren()
  for(const id of ['title','body','text','name','ref']) text(id,'')
}
function connected(ok){
  $('controls').disabled=!ok
  $('retry').hidden=ok
  $('connection').classList.toggle('online',ok)
  text('connection',ok?'● Conectado':'Sin conexión')
}
async function api(command){
  const token=session
  const header=typeof command==='string'?command:JSON.stringify(command).replace(/[^\x20-\x7e]/g,c=>'\\u'+c.charCodeAt(0).toString(16).padStart(4,'0'))
  const controller=new AbortController()
  const timer=setTimeout(()=>controller.abort(),5500)
  try{
    const r=await fetch('/api',{method:'POST',signal:controller.signal,headers:{'X-Lumen-Pin':pin,'X-Lumen-Command':header}})
    if(token!==session) throw new Error('Sesión cerrada.')
    if(r.status===403 || r.status===429){
      logout()
      throw new Error(r.status===429?'Espera un minuto antes de volver a intentar.':'Verifica el PIN de la consola.')
    }
    if(!r.ok) throw new Error('La consola no pudo procesar la solicitud.')
    if(r.status===202)return null
    const data=await r.json()
    if(token!==session) throw new Error('Sesión cerrada.')
    if(data.error)throw new Error(data.error)
    return data
  }catch(e){
    if(e.name==='AbortError'||e instanceof TypeError){
      if(token===session)connected(false)
      throw new Error('Comprueba el Wi-Fi y que LUMEN siga abierto.')
    }
    throw e
  }finally{clearTimeout(timer)}
}
async function run(fn){
  if(busy)return
  busy=true
  text('notice','')
  try{await fn()}catch(e){text('notice',e.message)}
  finally{busy=false}
}
function options(id,items,start){
  const select=$(id)
  select.replaceChildren(...items.map((name,i)=>new Option(name,i)))
  select.value=String(start)
}
function update(s){
  const changed=key=>JSON.stringify(state?.[key])!==JSON.stringify(s[key])
  if(changed('bibles')){
    options('translation',s.bibles,s.bible)
    reset()
  }
  if(changed('displays')||changed('display')) options('display',s.displays,s.display)
  if(changed('program')){
    $('queue').replaceChildren()
    if(!s.program.length)text('queue','Todavía no hay elementos en el programa.')
    s.program.forEach((title,index)=>{
      const li=document.createElement('li'),label=document.createElement('div'),button=document.createElement('button')
      label.textContent=(index+1)+' · '+title
      button.textContent='Proyectar'
      button.onclick=()=>send({action:'item',index,title})
      li.append(label,button)
      $('queue').append(li)
    })
  }
  state=s
  connected(true)
  text('title',s.title)
  text('body',s.body||'')
  text('status',!s.open?'Pantalla cerrada':s.video?s.paused?'Pausado':'Reproduciendo':'En pantalla')
  $('video').hidden=$('pause').hidden=!s.video
  $('stop').hidden=!s.open
  const pause=$('pause')
  pause.title=s.paused?'Reanudar':'Pausar'
  pause.setAttribute('aria-label',pause.title)
  pause.querySelector('path').setAttribute('d',s.paused?'M7 4L20 12 7 20Z':'M8 5V19M16 5V19')
  text('black',s.cover===false?'Mostrar pantalla':'Pantalla negra')
  text('base',s.cover===true?'Restaurar':'Pantalla base')
  text('clock',clock(s.time)+' / '+clock(s.length))
  $('seek').disabled=s.length<=0
  for(const [name,id] of [['voice',1],['music',2]])document.querySelector('[data-c="'+name+'"]').setAttribute('aria-pressed',s.track===id)
  if(draft&&(draft.generation!==s.generation||draft.track!==s.track||!s.video)){
    cancelSeek()
    text('notice','Cambió la reproducción. Elige otra vez la posición.')
  }
  if(document.activeElement!==$('volume')){
    $('volume').value=s.volume
    text('level',s.volume+' %')
  }
}
async function sync(){
  const data=await api({action:'snapshot'})
  update(data)
}
async function load(){
  const oldBook=$('book').value
  catalog=await api({action:'catalog'})
  options('book',catalog.books,oldBook||42)
  number=null
  $('song').hidden=true
  filterSongs()
}
function pair(code){
  return run(async()=>{
    pin=code
    $('pin').value=''
    $('login').querySelector('button').disabled=true
    text('connection','Vinculando…')
    try{
      await sync()
      await load()
      $('pair').hidden=true
      $('desk').hidden=false
    }catch(error){
      logout()
      throw error
    }finally{
      $('login').querySelector('button').disabled=false
    }
  })
}
$('login').onsubmit=e=>{
  e.preventDefault()
  pair($('pin').value)
}
function scan(){
  if(!location.hash.startsWith('#pin='))return
  const code=location.hash.slice(5)
  history.replaceState(null,'',location.pathname)
  if(/^[0-9]{8}$/.test(code) && $('desk').hidden)pair(code)
}
window.addEventListener('hashchange',scan)
scan()
$('retry').onclick=()=>run(sync)
$('refresh').onclick=()=>run(async()=>{await sync();await load()})
$('logout').onclick=logout
function send(cmd){
  run(async()=>{
    const data=await api(cmd)
    if(data)update(data)
    else{
      await new Promise(resolve=>setTimeout(resolve,230))
      await sync()
    }
  })
}
document.querySelectorAll('[data-c]').forEach(b=>b.onclick=()=>send(b.dataset.c))
document.querySelectorAll('[data-tab]').forEach(b=>b.onclick=()=>{
  document.querySelectorAll('[data-tab]').forEach(t=>{
    $(t.dataset.tab).hidden=t!==b
    t.setAttribute('aria-pressed',t===b)
  })
})
$('open').onclick=()=>send({action:'open',display:Number($('display').value)})
$('volume').oninput=()=>text('level',$('volume').value+' %')
$('volume').onchange=()=>send({action:'volume',value:Number($('volume').value)})
function cancelSeek(){draft=null;$('position').hidden=true}
$('seek').onclick=()=>{
  draft={action:'seek',generation:state.generation,track:state.track}
  $('position').hidden=false
  $('timeline').max=state.length
  $('timeline').value=state.time
  $('timeline').oninput()
}
$('timeline').oninput=()=>text('target',clock(+$('timeline').value))
$('cancel').onclick=cancelSeek
$('apply').onclick=()=>{
  if(!draft||busy)return
  send({...draft,position:Number($('timeline').value)})
  cancelSeek()
}
function reset(){
  edit++
  prepared=null
  $('results').hidden=$('preview').hidden=true
}
for(const id of ['translation','book','chapter','range','query']) $(id).oninput=reset
$('book').onchange=()=>{$('chapter').value=1;$('range').value=1;reset()}
function row(title,body,action){
  const b=document.createElement('button'),name=document.createElement('strong'),detail=document.createElement('span')
  b.className='remote-result'
  name.textContent=title
  detail.textContent=body
  b.append(name,detail)
  b.onclick=action
  return b
}
function preview(p,data){
  prepared=p
  text('ref',data.title)
  text('text',data.text)
  $('preview').hidden=false
  $('preview').scrollIntoView({block:'nearest'})
}
$('passage').onsubmit=e=>{
  e.preventDefault()
  run(async()=>{
    reset()
    const m=$('range').value.trim().match(/^(\d+)(?:\s*[-–]\s*(\d+))?$/)
    if(!m)throw new Error('Escribe un versículo o un rango como 16-18.')
    const request={action:'passage',bible:+$('translation').value,book:+$('book').value+1,chapter:+$('chapter').value,first:+m[1],last:+(m[2]||m[1])}
    const version=edit,data=await api({...request,show:false})
    if(version===edit)preview(request,data)
  })
}
$('show').onclick=()=>{if(prepared)send({...prepared,show:true})}
$('search').onsubmit=e=>{
  e.preventDefault()
  run(async()=>{
    reset()
    const version=edit,bible=+$('translation').value
    const {results}=await api({action:'search',bible,query:$('query').value})
    if(version!==edit)return
    $('results').hidden=false
    $('results').replaceChildren(...results.map(v=>row(v.title,v.text,()=>{
      $('book').value=v.book-1
      $('chapter').value=v.chapter
      $('range').value=v.first
      preview({action:'passage',bible,book:v.book,chapter:v.chapter,first:v.first,last:v.last},v)
    })))
    if(!results.length)text('results','Sin coincidencias.')
    $('results').scrollTop=0
  })
}
function filterSongs(){
  const q=fold($('filter').value.trim())
  const rows=[]
  catalog.songs.forEach(([title,available],i)=>{
    const n=i+1,label=String(n).padStart(3,'0')+' · '+title
    if(/^\d+$/.test(q)?Number(q)!==n:!q.split(/\s+/).every(t=>fold(label).includes(t)))return
    const button=row(label,available?'Seleccionar pista':'Video no vinculado',()=>{
      number=n
      $('songList').querySelector('.selected')?.classList.remove('selected')
      button.classList.add('selected')
      text('name',label)
      $('song').hidden=false
      $('song').scrollIntoView({block:'nearest'})
    })
    button.disabled=!available
    rows.push(button)
  })
  text('count',rows.length+' de '+catalog.songs.length+' himnos')
  $('songList').replaceChildren(...rows)
  $('songList').scrollTop=0
}
$('filter').oninput=()=>{number=null;$('song').hidden=true;filterSongs()}
$('play').onclick=()=>{if(number)send({action:'song',number,track:+$('track').value})}
setInterval(async()=>{
  if(document.hidden||$('desk').hidden||busy||polling||$('controls').disabled)return
  polling=true
  const token=session
  try{
    const data=await api({action:'snapshot'})
    if(!busy&&token===session)update(data)
  }catch(e){text('notice',e.message)}
  finally{polling=false}
},1200)
