const {chromium}=require('playwright'),fs=require('fs'),assert=require('node:assert/strict')
const read=p=>fs.readFileSync(p,'utf8')
const html=read('crates/app/src/phone.html').replace('/*tokens*/',read('src/tokens.css')).replace('/*remote*/',read('src/remote/remote.css')).replace('/*client*/',()=>read('crates/app/src/phone.js'))
;(async()=>{
const browser=await chromium.launch({executablePath:process.env.LUMEN_TEST_EXECUTABLE,channel:process.env.LUMEN_TEST_EXECUTABLE?undefined:process.env.LUMEN_TEST_BROWSER||'msedge',headless:true})
try{
const page=await browser.newPage({viewport:{width:375,height:812},isMobile:true,hasTouch:true})
page.setDefaultTimeout(4000)
let calls=[],errors=[]
page.on('pageerror',e=>errors.push(e.message))
const state={title:'Juan 3:16',body:'Texto de prueba',open:true,cover:null,video:false,paused:false,time:0,length:0,volume:80,track:1,generation:1,displays:['Pantalla 1'],display:0,bibles:['RV1909','BLL'],bible:0,program:['Juan 3:16','001 · Cantad alegres al Señor']}
await page.route('**/*',async route=>{
 const req=route.request()
 if(req.url()==='http://localhost/')return route.fulfill({body:html,contentType:'text/html'})
 if(req.headers()['x-lumen-pin']!=='12345678')return route.fulfill({status:403,body:''})
 const cmd=JSON.parse(req.headers()['x-lumen-command'])
 calls.push(cmd)
 let data=state
 if(cmd.action==='catalog')data={books:Array.from({length:66},(_,i)=>i===42?'Juan':String(i+1)),songs:read('resources/adventista-2009.txt').trim().split(/\r?\n/).map(s=>[s.split('|')[0],true])}
 if(cmd.action==='passage') {
   if(cmd.show)state.title='Juan 3:16–18'
   else data={title:'Juan 3:16–18',text:'Ejemplo de un pasaje'}
 }
 if(cmd.action==='song')Object.assign(state,{video:true,title:'Himno 001',length:190000,time:3000,track:cmd.track})
 await route.fulfill({json:data})
})
await page.goto('http://localhost/#pin=12345678')
await page.waitForSelector('#desk')
await page.waitForFunction(()=>!busy)
assert.equal(page.url(),'http://localhost/')
assert.equal(await page.inputValue('#pin'),'')
assert.deepEqual(calls.slice(0,2).map(c=>c.action),['snapshot','catalog'])
await page.click('#logout')
await page.goto('http://localhost/#pin=00000000')
await page.waitForSelector('#notice:not(:empty)')
assert.equal(page.url(),'http://localhost/')
assert(await page.isVisible('#pair'))
await page.reload()
const click=s=>page.locator(s).click(),fill=(s,t)=>page.locator(s).fill(t)
await fill('#pin','00000000');await click('#login button');await page.waitForSelector('#notice:not(:empty)')
await fill('#pin','12345678');await click('#login button');await page.waitForSelector('#desk')
await page.waitForFunction(()=>!busy)
await fill('#range','16-18');await click('#passage button');await page.waitForSelector('#preview')
assert.equal(state.title,'Juan 3:16')
await click('#show');await page.waitForFunction(()=>document.querySelector('#title').textContent.includes('18'))
await click('[data-tab=songs]');await fill('#filter','001')
await click('#songList button');await page.selectOption('#track','2');await click('#play')
await page.waitForSelector('#video')
await page.waitForFunction(()=>!busy)
await click('#seek');await page.locator('#timeline').fill('60000');await click('#apply')
await page.waitForFunction(()=>!busy)
assert(calls.some(c=>c.action==='seek'&&c.position===60000&&c.track===2))
await click('[data-tab=program]');await click('#queue button >> nth=1')
await page.waitForFunction(()=>!busy)
assert(calls.some(c=>c.action==='item'&&c.index===1))
for(const width of [320,375,430,768]){
 await page.setViewportSize({width,height:812})
 for(const tab of ['bible','songs','program']){
 await click('[data-tab='+tab+']')
 assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),tab+' width '+width)
 }}
await click('#logout');assert(await page.isVisible('#pair'))
assert.deepEqual(errors,[])
console.log('OK mobile 320/375/430/768, pairing, preview, projection, track, seek, program, logout')
}finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
