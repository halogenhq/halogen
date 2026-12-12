const $ = (s,root=document)=>root.querySelector(s)
const $$ = (s,root=document)=>Array.from(root.querySelectorAll(s))
const html = v=>String(v??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const icon = (name,size='')=>`<i data-lucide="${name}" class="i${size}" aria-hidden="true"></i>`
function icons(){
  if(window.lucide) lucide.createIcons({attrs:{'aria-hidden':'true'},nameAttr:'data-lucide'})
  $$('svg[data-lucide]').forEach(el=>el.removeAttribute('data-lucide'))
}
const btn = (action,body,cls='ghost sm',attrs='')=>`<button type="button" class="${cls}" data-do="${action}" ${attrs}>${body}</button>`
const ib = (action,name,title,cls='ghost sm icon')=>btn(action,icon(name),cls,`aria-label="${html(title)}" data-tip="${html(title)}"`)
const options = (values,value)=>values.map(v=>`<option ${v===value?'selected':''}>${html(v)}</option>`).join('')
const select = (key,values,value,label=key)=>`<span class="select"><select name="${key}" aria-label="${label}">${options(values,value)}</select>${icon('chevron-down',14)}</span>`
const field = (name,control,extra='')=>`<label class="field ${extra}"><span class="label">${name}</span>${control}</label>`
const avatar = name=>`<span class="avatar" aria-hidden="true">${html(name.split(' ').map(s=>s[0]).join('').slice(0,2))}</span>`
const person = name=>`<span class="person">${avatar(name)}${html(name)}</span>`
const dot = key=>`<span class="dot" style="background:var(--${({'In review':'warning',Ready:'success',Published:'info',Approved:'success',Pending:'warning',Spam:'danger','In person':'info'})[key]||'gray'})"></span>`
const statusLabel = key=>`<span class="status">${dot(key)}${key}</span>`
const mark = '<span class="mark" aria-hidden="true"><svg viewBox="0 0 24 24" fill="currentColor"><path d="M1 6h8V4h14v6h-3c-3 0-5 1-5 4 0 2 2 3 4 3v3H5v-3c3 0 5-1 5-4C6 13 2 10 1 6Z"/></svg></span>'
const main=$('main'), sidebar=$('#sidebar'), popup=$('#popup'), dialog=$('dialog'), root=document.documentElement
const system=matchMedia('(prefers-color-scheme:dark)'), mobile=matchMedia('(max-width:900px)')
const shortcut=/Mac|iPhone|iPad/.test(navigator.platform)?'⌘':'Ctrl '
let theme='system',tenant='The Forge',unread=true,screenName='',current
root.dataset.border='hairline'
function setTheme(v){
  theme=v
  root.dataset.theme=theme==='system'?(system.matches?'dark':'light'):theme
  mockup()
}
system.onchange=()=>setTheme(theme)
const groups={
  '':['Dashboard','Activity'],
  Newsroom:['Posts','Categories','New post','Comments','Media'],
  Events:['Meetups','Venues','Calendar'],
  Audience:['Overview','Subscribers','Issues'],
  Administration:['Staff','Tags','Redirects','Analytics']
}
const navIcons=['layout-dashboard','activity','newspaper','','file-plus','message-square','image','users','map-pin','calendar','chart-line','mail','book-open','id-card','tag','corner-up-right','chart-column']
const navNames=Object.values(groups).flat()
const slugify=s=>s.toLowerCase().replaceAll('.','').replace(/[^a-z0-9]+/g,'-').replace(/^-|-$/g,'')
const navIcon=name=>navIcons[navNames.indexOf(name)]
const collapsed=new Set(['Administration'])
function renderSidebar(){
  let pos=$('nav',sidebar)?.scrollTop||0
  sidebar.innerHTML=`<div class="workspace between">${btn('tenant',mark+tenant+icon('chevrons-up-down',14),'tenant') }
    ${ib('bell','bell',unread?'Notifications, unread':'Notifications','ghost sm icon bell'+(unread?' unread':''))}</div>
    ${btn('palette',icon('search',14)+`Search <kbd class="end">${shortcut}K</kbd>`,'search-open')}
    <nav aria-label="Main">${Object.entries(groups).map(([group,items])=>`${group?btn('group',group+'<span class="end"></span>'+icon('chevron-right',12),'group',`aria-expanded="${!collapsed.has(group)}" data-group="${group}"`):''}
    <div ${collapsed.has(group)?'hidden':''}>${items.map(name=>{
      const key=slugify(name), active=key===screenName||(name==='Posts'&&current&&screenName!=='new-post')
      const count=name==='Comments'?pendingCount:name==='Calendar'?1:null
      return `<a href="#${key}" class="${active?'active ':''}${navIcon(name)?'':'child'}" ${active?'aria-current="page"':''} ${name==='Analytics'?'target="_blank" rel="noopener"':''}>${navIcon(name)?icon(navIcon(name)):''}${name}${name==='Analytics'?icon('arrow-up-right',12):''}${count!==null?`<span class="count end">${count}</span>`:''}</a>`
    }).join('')}</div>`).join('')}</nav>
    ${btn('user',avatar('Minh Nguyen')+'Minh Nguyen<span class="end"></span>'+icon('chevrons-up-down',14),'account')}`
  $('nav',sidebar).scrollTop=pos
}
function header(title,actions='',parent='',record=false){
  return `<header class="topbar"><div class="row breadcrumb">
  ${ib('drawer','menu','Open navigation','drawer-open ghost sm icon')}
  ${parent?parent+'<span class="meta">/</span>':''}
  ${record?html(title):`<h1>${html(title)}</h1>`}</div><div class="actions">${actions}</div></header>`
}
function drawer(show){
  $('#shade').hidden=!show
  sidebar.classList.toggle('open',show)
  main.inert=show
  $('#mock').inert=show
  if(show) $('.tenant').focus()
  else $('.drawer-open')?.focus()
}
mobile.onchange=()=>{if(!mobile.matches&&sidebar.classList.contains('open'))drawer(false)}
const handlers={
  group(el){let g=el.dataset.group;collapsed.has(g)?collapsed.delete(g):collapsed.add(g);el.nextElementSibling.hidden=collapsed.has(g);el.setAttribute('aria-expanded',!collapsed.has(g))},
  drawer:()=>drawer(true),
  go:(el,key,id)=>{if(dialog.open)dialog.close();go(key+(id?'/'+id:''))},
  close:()=>closeDialog(),
  popupClose:()=>hidePopup(true),
  tenant:el=>menu(el,['The Forge','The Anvil'].map((n,i)=>[n,'switchTenant:'+i,tenant===n?'check':''])),
  switchTenant(el,i){tenant=+i?'The Anvil':'The Forge';render();toast(tenant)},
  bell(el){unread=false;el.classList.remove('unread');el.setAttribute('aria-label','Notifications');menu(el,[['Minh Nguyen moved the post to Ready','go:view:60','newspaper'],[pendingCount+' pending comments','go:comments','message-square']])},
  user:el=>menu(el,[['Profile','go:profile','user'],['Style guide','go:style-guide','book-open'],['Contributor portal','go:contributor-portal','arrow-up-right'],null,'Theme',...['Light','Dark','System'].map(t=>[t,'theme:'+t.toLowerCase(),t.toLowerCase()===theme?'check':'']),null,['Log out','go:login','log-out']],true),
  theme:(el,v)=>setTheme(v),
  setting(el,k){if(k==='theme')setTheme(root.dataset.theme==='light'?'dark':'light')
    else {root.dataset[k]=k==='brand'?(root.dataset.brand==='forge'?'default':'forge'):(root.dataset.border==='hairline'?'strict':'hairline');mockup()}
    $('#mock [data-do="setting:'+k+'"]').focus()},
  vietnamese(){ $('#sample').hidden=!$('#sample').hidden;$('#mock [data-do=vietnamese]').setAttribute('aria-expanded',!$('#sample').hidden) }
}
function mockup(){
  const sampleOpen=$('#sample')&&!$('#sample').hidden
  const toggle=(key,label,v)=>btn('setting:'+key,v,'',`aria-label="${label}: ${v}" title="${label}"`)
  $('#mock').innerHTML=`<div id="sample" lang="vi" class="stack" hidden><h2>Bài viết</h2><div class="row label">Tạo bài viết <span class="primary">Lưu thay đổi</span></div>${statusLabel('Đã xuất bản')}<span class="label">Người đánh giá</span><h1>Đăng nhập vào tài khoản</h1><div class="small">Thứ Hai, 12 tháng 12</div><div>1.500.000 ₫</div><div class="small">ẤẪẬỢỸ ấẫậợỹ</div></div>
  <div class="settings">${toggle('theme','Theme',root.dataset.theme==='dark'?'Dark':'Light')}${toggle('brand','Brand',root.dataset.brand==='forge'?'The Forge':'Default')}${toggle('border','Control borders',root.dataset.border==='strict'?'Strict 3:1':'Labelled hairline')}${btn('vietnamese','VI','','aria-label="VI, Vietnamese sample" aria-expanded="false"')}</div>`
  if(sampleOpen)handlers.vietnamese()
}
function go(path){
  if(location.hash==='#'+path) render()
  else location.hash=path
}
function render(){
  hidePopup()
  if(dialog.open)dialog.close()
  if(sidebar.classList.contains('open'))drawer(false)
  let [key,id]=location.hash.slice(1).split('/')
  const record=['view','edit','discussion','post-tags','seo','preview'].includes(key)
  current=record?posts.find(p=>p.id===Number(id))||posts.find(p=>p.id===60):null
  screenName=key||'posts'
  sidebar.hidden=screenName==='login'
  document.body.classList.toggle('auth',sidebar.hidden)
  if(screenName==='new-post')current=newPost()
  renderSidebar()
  if(screenName==='posts')renderPosts()
  else if(current)renderRecord()
  else if(screenName==='dashboard')dashboard()
  else if(screenName==='login')login()
  else auxiliary()
  main.scrollTop=0
  main.focus({preventScroll:true})
  document.title=($('h1',main)?.textContent||'The Forge')+' · '+tenant
  icons()
}
window.addEventListener('hashchange',render)
document.addEventListener('click',e=>{
  let el=e.target.closest('[data-do]')
  if(e.target===$('#shade'))drawer(false)
  if(e.target.closest('a[href^="#"]')){
    if(sidebar.classList.contains('open'))drawer(false)
    if(e.target.closest('a').hash===location.hash)render()
  }
  if(!el)return
  let [action,...args]=el.dataset.do.split(':')
  if(popup.contains(el)&&!el.hasAttribute('data-stay')){
    const trigger=anchor
    hidePopup(true)
    if(action==='display')el=trigger
  }
  handlers[action]?.(el,...args)
})
document.addEventListener('keydown',e=>{
  if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'&&screenName!=='login'){
    e.preventDefault()
    if(dialog.open){if(dialog.classList.contains('palette'))closeDialog();return}
    hidePopup();if(sidebar.classList.contains('open'))drawer(false)
    palette()
  }
  if(e.key==='Escape'){
    if(!popup.hidden){e.preventDefault();hidePopup(true)}
    else if(!dialog.open&&sidebar.classList.contains('open'))drawer(false)
    else if(!$('#sample').hidden)handlers.vietnamese()
  }
  if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='s'&&$('#editor')&&!dialog.open){
    e.preventDefault();if(!$('#save').disabled)saveRecord()
  }
})

