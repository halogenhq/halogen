let anchor,tipTimer,closing=false
const reduced=matchMedia('(prefers-reduced-motion:reduce)')
function hidePopup(restore=false){
  if(popup.hidden)return
  popup.hidden=true
  popup.onchange=null
  anchor?.setAttribute('aria-expanded','false')
  if(restore&&anchor?.isConnected&&anchor.id!=='tagInput')anchor.focus({preventScroll:true})
  anchor=null
}
function showPopup(el,body,cls='',up=false,keepFocus=false){
  if(anchor===el&&!keepFocus){hidePopup(true);return}
  hidePopup();hideTip()
  anchor=el;anchor.setAttribute('aria-expanded','true')
  popup.className=cls;popup.innerHTML=body;popup.hidden=false
  icons()
  popup.dataset.up=String(up)
  alignPopup()
  if(!keepFocus)$('button,input,select',popup)?.focus({preventScroll:true})
}
function alignPopup(){
  if(!anchor||popup.hidden)return
  const box=anchor.getBoundingClientRect(),w=popup.offsetWidth,h=popup.offsetHeight
  const left=box.left<innerWidth/2?box.left:box.right-w
  const top=popup.dataset.up==="true"||box.bottom+h+8>innerHeight&&box.top>h?box.top-h-6:box.bottom+6
  popup.style.left=Math.max(8,Math.min(left,innerWidth-w-8))+'px'
  popup.style.top=Math.max(8,Math.min(innerHeight-h-8,top))+'px'
}
new ResizeObserver(alignPopup).observe(popup)
function menu(el,items,up=false){
  showPopup(el,items.map(item=>{
    if(!item)return '<hr>'
    if(typeof item==='string')return `<div class="xs meta">${item}</div>`
    const [label,action,i]=item
    return btn(action,(i?icon(i):'')+label,'menuitem'+(action.startsWith('delete')?' destructive':''))
  }).join(''),'menu',up)
}
document.addEventListener('pointerdown',e=>{
  hideTip()
  if(!popup.contains(e.target)&&!anchor?.contains(e.target))hidePopup()
})
document.addEventListener('focusin',e=>{
  if(!popup.contains(e.target)&&!anchor?.contains(e.target))hidePopup()
  if(e.target.matches('[data-tip]:focus-visible'))showTip(e.target)
})
popup.onkeydown=e=>{
  if(e.key==='Tab'){
    const items=$$('button,input,select',popup).filter(n=>n.offsetWidth)
    if(e.shiftKey&&e.target===items[0]||!e.shiftKey&&e.target===items.at(-1)){
      e.preventDefault()
      hidePopup(true)
    }
  }
  if(!['ArrowDown','ArrowUp'].includes(e.key)||e.target.matches('select,input'))return
  e.preventDefault()
  const buttons=$$('button',popup),pos=buttons.indexOf(e.target)
  buttons[(pos+(e.key==='ArrowDown'?1:-1)+buttons.length)%buttons.length].focus()
}
function hideTip(){clearTimeout(tipTimer);$('#tooltip').hidden=true}
function showTip(el){
  hideTip()
  if(dialog.open||!popup.hidden)return
  tipTimer=setTimeout(()=>{
    if(!el.isConnected)return
    const tip=$('#tooltip'),box=el.getBoundingClientRect()
    tip.textContent=el.dataset.tip;tip.hidden=false
    tip.style.left=Math.max(4,Math.min(innerWidth-tip.offsetWidth-4,box.left+box.width/2-tip.offsetWidth/2))+'px'
    tip.style.top=(box.top<36?box.bottom+6:box.top-tip.offsetHeight-6)+'px'
  },el.tagName==='BUTTON'?400:50)
}
document.addEventListener('mouseover',e=>{const el=e.target.closest('[data-tip]');if(el&&!el.contains(e.relatedTarget))showTip(el)})
document.addEventListener('mouseout',e=>{const el=e.target.closest('[data-tip]');if(el&&!el.contains(e.relatedTarget))hideTip()})
document.addEventListener('focusout',hideTip)
main.addEventListener('scroll',()=>{hidePopup();hideTip()})
window.addEventListener('resize',()=>{hidePopup();hideTip()})
function openDialog(body,cls='',focus=''){
  hidePopup();hideTip()
  if(dialog.open)dialog.close()
  closing=false;dialog.className=cls;dialog.innerHTML=body
  icons();dialog.showModal()
  if(focus)$(focus,dialog)?.focus()
  dialog.scrollTop=0
}
function closeDialog(){
  if(closing||!dialog.open)return
  if(reduced.matches)return dialog.close()
  closing=true;dialog.classList.add('closing')
  setTimeout(()=>{if(closing)dialog.close();closing=false},120)
}
dialog.oncancel=e=>{e.preventDefault();closeDialog()}
dialog.onclick=e=>{
  if(e.target===dialog){const r=dialog.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)closeDialog()}
}
const dialogHeader=(title,description='',close=true)=>`<header><h2 id="dialogTitle">${html(title)}</h2>${description?`<p class="small muted">${html(description)}</p>`:''}${close?ib('close','x','Close','ghost sm icon close'):''}</header>`
const footer=body=>`<footer class="row">${btn('close','Cancel','ghost')}<span class="end"></span>${body}</footer>`
function formDialog(title,body,submit,fn){
  openDialog(`<form>${dialogHeader(title)}<div class="dialogbody stack">${body}</div>${footer(`<button class="primary">${submit}</button>`)}</form>`,'','input,select')
  $('form',dialog).onsubmit=e=>{e.preventDefault();const data=new FormData(e.target);dialog.close();fn(data)}
}
function toast(title,description='',actions=[]){
  const host=$('#toasts'),el=document.createElement('div')
  el.className='toast'
  el.innerHTML=`${icon(description?'circle-check':'check')}<div class="grow"><div class="label">${html(title)}</div>${description?help(html(description)):''}</div>${actions.map(([name])=>`<button class="tiny ghost">${name}</button>`).join('')}`
  if(host.childElementCount>=3)host.firstElementChild.remove()
  host.append(el);icons()
  let timer,start,left=description?5000:2500
  function leave(){clearTimeout(timer);el.classList.add('leaving');setTimeout(()=>el.remove(),reduced.matches?0:150)}
  function resume(){clearTimeout(timer);start=performance.now();timer=setTimeout(leave,left)}
  function pause(){if(timer){clearTimeout(timer);timer=null;left-=performance.now()-start}}
  el.onmouseenter=pause;el.onmouseleave=()=>{if(!el.matches(':focus-within'))resume()}
  el.onfocusin=pause;el.onfocusout=()=>{if(!el.matches(':hover'))resume()}
  $$('button',el).forEach((b,i)=>b.onclick=()=>{leave();actions[i][1]()})
  resume()
}
const targets=id=>id?posts.filter(p=>p.id===+id):posts.filter(p=>selected.has(p.id))
function publish(el,id){
  const rows=targets(id),p=rows[0],one=rows.length===1
  openDialog(`<form>${dialogHeader(one?`Publish "${p.title}"`:`Publish ${rows.length} posts`,one?`Readers see "${p.title}" on the website.`:'Readers see these posts on the website.')}
    <div class="dialogbody field">${dateTime('','','Publish at')}${help('Leave it empty to publish now.')}</div>
    ${footer(btn('schedule','Schedule instead','secondary')+'<button class="primary" id="confirmPublish">Publish</button>')}</form>`,'publish-modal','[name=date]')
  const form=$('form',dialog)
  form.onsubmit=e=>{
    e.preventDefault()
    const schedule=!!(form.date.value||form.time.value)
    if(schedule&&(!form.date.value||!form.time.value))return handlers.schedule()
    let before=rows.map(r=>[r.published,r.scheduled,r.date,r.time])
    rows.forEach(r=>Object.assign(r,{published:!schedule,scheduled:schedule,date:form.date.value||'2026-12-12',time:form.time.value||'08:00'}))
    selected.clear();closeDialog();refresh()
    toast((one?'Post':'Posts')+(schedule?' scheduled':' published'),schedule?`Scheduled for ${dateLabel(form.date.value)}, ${form.time.value}.`:one?p.title+' is live.':rows.length+' posts are live.',[
      ['Undo',()=>{rows.forEach((r,i)=>{[r.published,r.scheduled,r.date,r.time]=before[i]});if(screenName==='posts')refresh();else if(screenName==='view')render();toast('Publication undone')}],
      ['View',()=>go('view/'+p.id)]
    ])
  }
}
function removePosts(el,id){
  const rows=targets(id),one=rows.length===1
  openDialog(`${dialogHeader(one?'Delete '+rows[0].title+'?':'Delete '+rows.length+' posts?',one?'This post will be permanently deleted.':'These posts will be permanently deleted.',false)}
    ${footer(`<button class="danger" id="confirmDelete">Delete ${one?'post':'posts'}</button>`)}`,'confirm','[data-do=close]')
  $('#confirmDelete').onclick=()=>{
    posts=posts.filter(p=>!rows.includes(p));selected.clear();closeDialog()
    if(current)go('posts');else refresh()
    toast(one?'Post deleted':'Posts deleted')
  }
}
function palette(){
  openDialog(`<div class="palette-input row">${icon('search')}<input id="dialogTitle" role="combobox" aria-label="Command palette" aria-autocomplete="list" aria-expanded="true" aria-controls="choices" placeholder="Type a page, an action or a record" autocomplete="off"><button data-do="close" aria-label="esc, Close"><kbd>esc</kbd></button></div>
    <div id="choices" role="listbox" aria-label="Results"></div>
    <div class="hints xs meta row"><kbd>↑</kbd><kbd>↓</kbd> to move <kbd>↵</kbd> to open <kbd>esc</kbd> to close</div>`,'palette','input')
  const input=$('input',dialog),list=$('#choices')
  let index=0,items=[]
  function highlight(i,scroll=true){
    if(!items.length)return
    index=(i+items.length)%items.length
    items.forEach((el,n)=>el.setAttribute('aria-selected',n===index))
    input.setAttribute('aria-activedescendant',items[index].id)
    if(scroll)items[index].scrollIntoView({block:'nearest'})
  }
  function results(){
    const q=input.value.toLowerCase().trim()
    const pages=navNames.filter(n=>['Dashboard','Activity','Posts','New post','Comments','Media'].includes(n)&&n.toLowerCase().includes(q)).map(n=>[n,slugify(n),navIcon(n),groups.Newsroom.includes(n)?'Newsroom':''])
    const records=posts.filter(p=>!q||p.title.toLowerCase().includes(q)||String(p.id)===q.replace('#','')).sort((a,b)=>q?Number(b.title.toLowerCase().startsWith(q))-Number(a.title.toLowerCase().startsWith(q)):0).slice(0,10).map(p=>[p.title,'view/'+p.id,'newspaper','',p.id])
    const actions='create post'.includes(q)?[['Create post','new-post','plus']]:[]
    let n=0
    const group=(title,rows)=>rows.length?`<div role="group" aria-label="${title}"><div class="xs meta">${title}</div>${rows.map(([label,path,i,group,id])=>{
      const pos=label.toLowerCase().indexOf(q)
      const name=q&&pos>=0?html(label.slice(0,pos))+'<strong>'+html(label.slice(pos,pos+q.length))+'</strong>'+html(label.slice(pos+q.length)):html(label)
      return `<div role="option" id="result${n++}" data-do="go:${path}">${icon(i)}${id?`<span class="mono meta">#${id}</span>`:''}<span class="clip">${name}</span><span class="xs meta end">${group}</span></div>`
    }).join('')}</div>`:''
    list.innerHTML=(q?group('Records',records)+group('Pages',pages)+group('Actions',actions):group('Actions',actions)+group('Pages',pages)+group('Records',records))||'<div class="small muted none">No matching results.</div>'
    icons();items=$$('[role=option]',list);input.removeAttribute('aria-activedescendant');highlight(0,false);list.scrollTop=0
  }
  input.oninput=results
  input.onkeydown=e=>{
    if(['ArrowUp','ArrowDown','Enter'].includes(e.key)){
      e.preventDefault()
      if(e.key==='Enter')items[index]?.click()
      else highlight(index+(e.key==='ArrowUp'?-1:1))
    }
  }
  list.onmousemove=e=>{let item=e.target.closest('[role=option]');if(item)highlight(items.indexOf(item),false)}
  results()
}
function login(){
  main.innerHTML=`<section class="login">${mark}<h1>Log in to your account</h1>
  <p class="small muted">For The Forge's staff: New colleagues set their password from the link in their invitation.</p>
  <form class="stack" id="loginForm">
  ${field('Email address','<input class="control" type="email" autocomplete="username" required>')}
  <div class="field"><div class="between full"><label for="password" class="label">Password</label>${btn('forgot','Forgot password?','link muted')}</div>
  <div class="box"><input type="password" id="password" autocomplete="current-password" required>${ib('reveal','eye','Show password')}</div></div>
  <label class="row small"><input type="checkbox" id="remember">Remember me</label>
  <button class="primary">Log in</button></form>
  <div class="or xs meta">or</div>${btn('go:dashboard',icon('github')+'Sign in with GitHub','secondary full')}</section>`
  try {$('input[type=email]',main).value=localStorage.getItem('forge-demo-email')||'';$('#remember').checked=!!$('input[type=email]',main).value} catch {}
  $('#loginForm').onsubmit=e=>{
    e.preventDefault()
    try {if($('#remember').checked)localStorage.setItem('forge-demo-email',$('input[type=email]',main).value);else localStorage.removeItem('forge-demo-email')} catch {}
    go('dashboard')
  }
}
Object.assign(handlers,{
  palette,publish,delete:removePosts,
  schedule(){
    const form=$('form',dialog)
    form.date.required=form.time.required=true
    $('#confirmPublish').textContent='Schedule'
    $('[data-do=schedule]').hidden=true
    ;(form.date.value?form.time:form.date).focus()
    form.reportValidity()
  },
  reveal(el){const f=$('#password'),show=f.type==='password';f.type=show?'text':'password';el.innerHTML=icon(show?'eye-off':'eye');el.dataset.tip=show?'Hide password':'Show password';el.setAttribute('aria-label',el.dataset.tip);icons();f.focus()},
  forgot(){formDialog('Forgot password?',field('Email address','<input type="email" class="control" name="email" required>'),'Reset password',()=>toast('Password reset requested'))},
  sync(){toast('Partner feed synced')},
  import(){formDialog('Import posts',field('CSV file','<input type="file" name="csv" accept=".csv" required>')+help('Use the Title and Slug columns from an exported file.'),'Import',async data=>{
    const lines=(await data.get('csv').text()).trim().split(/\r?\n/).slice(1)
    let count=0
    for(const line of lines){
      const values=line.split(/,(?=(?:[^"]*"[^"]*")*[^"]*$)/).map(s=>s.replace(/^"|"$/g,'').replaceAll('""','"'))
      const title=values[0]?.trim();if(!title)continue
      posts.unshift({...newPost(),title,slug:slugify(values[2]||title)});nextId++;count++
    }
    resetList();toast(count+' posts imported')
  })}
})
setTheme('system')
render()

