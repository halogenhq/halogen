let draft,baseline
function newPost(){
  return {id:nextId,title:'',author:'Minh Nguyen',stage:'Pitch',tags:[],slug:'',category:'News',excerpt:'',body:'',cover:'',date:'',time:'',fee:0,published:false,comments:0,created:'Dec 12, 2026'}
}
const visibility={Public:'Anyone on the website.',Members:'Readers who are signed in.',Private:'Only the staff.'}
const dataField=(key,type='text',attrs='')=>`<input name="${key}" class="control" type="${type}" value="${html(draft[key])}" ${attrs}>`
const read=(label,val)=>`<div class="field"><div class="label">${label}</div>${val}</div>`
const check=(key,label,help)=>`<label class="check row"><input type="checkbox" name="${key}" ${draft[key]?'checked':''}><span class="label">${label}<span class="small muted">${help}</span></span></label>`
const segment=(key,values)=>`<div class="segment">${values.map(v=>btn('set:'+key+':'+v,(key==='stage'?dot(v):'')+v,'',`aria-pressed="${v===draft[key]}"`)).join('')}</div>`
const required='<span class="meta" aria-hidden="true">*</span>'
const help=s=>`<span class="small muted">${s}</span>`
const error=(k,text)=>`<span class="error small" hidden id="${k}Error">${icon('circle-alert',14)}${text}</span>`
function dateTime(date='',time='',key='Published at'){
  return `<fieldset><legend>${key}</legend><div class="datepair row wrap"><input class="control" type="date" name="date" value="${date}" aria-label="${key} date"><input class="control" type="time" name="time" value="${time}" aria-label="${key} time"><span class="xs meta">GMT+7</span></div></fieldset>`
}
function renderRecord(){
  let p=current,create=screenName==='new-post',edit=screenName==='edit'||create,mode=edit?'Edit':({'view':'View',discussion:'Comments','post-tags':'Tags',seo:'SEO preview',preview:'Preview'})[screenName]
  const paths={View:'view',Edit:'edit',Comments:'discussion',Tags:'post-tags','SEO preview':'seo'}
  const actions=ib('go:preview:'+p.id,'eye','Preview','ghost icon sm wide')+ib('go:view:'+p.id,'arrow-up-right','View','ghost icon sm wide')+btn('go:discussion:'+p.id,icon('message-square')+'<span class="count">3</span>','ghost sm wide','aria-label="Discussion, 3" data-tip="Discussion"')+ib('recordMenu','ellipsis','More actions')
  const bar=header(create?'New post':mode,create?'':actions,`<a href="#posts">Posts</a>${create?'':`<span class="meta">/</span><a class="clip" href="#view/${p.id}">${html(p.title)}</a>`}`,true)
  main.innerHTML=bar+(create?'':`<div class="recordbar"><nav class="tabs" aria-label="Record">${Object.entries(paths).map(([name,key])=>`<a class="${name===mode?'active':''}" href="#${key}/${p.id}" ${name===mode?'aria-current="page"':''}>${name}${key==='discussion'?`<span class="count">${p.comments}</span>`:''}</a>`).join('')}</nav></div>`)+
    `<div class="title"><h1>${create?'New post':(edit?'Edit ':'')+html(p.title)}</h1>
    ${edit?help('Renamed posts keep their old /posts/ links.'):`<div class="row wrap small muted">${person(p.author)}${statusLabel(p.stage)}${p.category}<span>${p.minutes??4} min read</span></div>`}</div>`
  if(edit)editForm(p)
  else main.insertAdjacentHTML('beforeend',viewPage(p,mode))
}
function category(key,label,values){
  return `<div class="field"><div class="label">${label}</div><div class="category">${select(key,['',...values],draft[key],label)}${ib('clearField:'+key,'x','Clear '+label,'ghost tiny icon clear-select')}</div></div>`
}
function tags(){
  return draft.tags.map((v,i)=>`<span class="tag xs">${html(v)}${ib('dropTag:'+i,'x','Remove '+v,'icon')}</span>`).join('')
}
function cover(){
  return `${draft.cover?`<img src="${draft.cover}" alt="Post cover">`:''}
  <div>${draft.cover?`<div class="label">${html(draft.filename||'rust-release.jpg')}</div><div class="xs meta">${draft.fileinfo||'1.2 MB · 1600 × 900'}</div>`:''}
  <div class="row">${btn('replace',draft.cover?'Replace':'Add cover','secondary sm')}${draft.cover?btn('removeCover','Remove','ghost sm destructive'):''}</div></div>`
}
function richEditor(){
  const tools=[['bold','bold','Bold'],['italic','italic','Italic'],['createLink','link','Link'],null,['insertUnorderedList','list','Bullet list'],['insertOrderedList','list-ordered','Numbered list'],null,['formatBlock','code','Code'],null,['undo','undo-2','Undo'],['redo','redo-2','Redo']]
  return `<div class="field span"><div class="label" id="articleLabel">Content</div>
  <div class="rich box"><div class="richbar row">${tools.map(t=>t?ib('format:'+t[0],t[1],t[2]):'<span></span>').join('')}</div>
  <div id="article" contenteditable="true" role="textbox" aria-multiline="true" aria-labelledby="articleLabel">${draft.body}</div></div></div>`
}
function editForm(p){
  draft={subcategory:'Releases',reviewer:'Minh Nguyen',minutes:4,licensed:true,visibility:'Public',allow:'Yes',featured:false,expires:'',seo:p.title+' | '+tenant,canonical:'',...structuredClone(p)}
  baseline=JSON.stringify(draft)
  main.insertAdjacentHTML('beforeend',`<form id="editor" novalidate><div class="columns"><div class="primary-col"><div class="measure">
  <h2>Content</h2>
  <div class="fields">
  ${read('Author',person(draft.author))}
  ${field('Title '+required,dataField('title','text','required aria-describedby="titleError"')+error('title','Enter a title.'),'span')}
  <fieldset class="span"><legend>Stage</legend>${segment('stage',stages)}</fieldset>
  <div class="field span"><label for="tagInput" class="label">Tags</label><div class="box tags"><span id="tags">${tags()}</span><input type="text" id="tagInput" placeholder="Add a tag" autocomplete="off"></div></div>
  ${category('category','Category',categories)}${category('subcategory','Subcategory',['Releases','Engineering','Community','Guides'])}
  <div class="field span"><div id="reviewerLabel" class="label">Reviewer</div>${btn('reviewer',reviewer(),'box reviewer','aria-describedby="reviewerLabel"')}</div>
  <div class="field span"><label for="excerpt" class="label">Excerpt ${required}</label><textarea id="excerpt" name="excerpt" maxlength="500" rows="4" required aria-describedby="excerptError">${html(p.excerpt)}</textarea>${error('excerpt','Enter an excerpt.')}
  <div class="between full">${help("The teaser under the headline, which a post needs before it's ready.")}<span id="counter" class="xs meta">${p.excerpt.length} / 500</span></div></div>
  ${richEditor()}
  <div class="field span"><div class="label">Cover</div><div class="row wrap cover">${cover()}</div><input type="file" id="coverFile" accept="image/*" hidden>${help('Up to 2048 KB. An aspect ratio of 16:9. At least 640 px wide.')}</div>
  <div class="span">${check('licensed','Licensed cover','The magazine holds the rights to this cover.')}</div>
  ${field('Reading time',`<span class="box minutes"><input type="number" name="minutes" min="1" value="${p.minutes??4}"><span class="small meta">min</span></span>`)}
  ${field('Fee',`<span class="box fee"><span class="small meta">₫</span><input name="fee" type="number" min="0" value="${p.fee||''}"></span>`+help('What the magazine pays a freelance writer.'))}
  ${read('Created',p.created+', 09:12')}${read('Words',`<span id="words">${p.words??(p.body?27:0)}</span>`)}
  </div></div></div>
  <aside class="properties editaside" aria-label="Post settings">
  <section class="stack"><div><div class="between"><h3>Publishing</h3>${btn('publishDraft','Publish now','tiny')}</div><div class="xs muted">When and to whom readers see the post.</div></div>
  <label class="between label">Published<input name="published" type="checkbox" role="switch" ${p.published?'checked':''}></label>
  ${dateTime(p.date,p.time)}
  ${field('Expires on',dataField('expires','date')+help('The last day the post is shown.'))}
  <fieldset class="visibility"><legend>Visibility</legend>${Object.entries(visibility).map(([v,d])=>`<label class="row"><input type="radio" name="visibility" value="${v}" ${v===draft.visibility?'checked':''}><span class="label">${v}<span class="xs muted">${d}</span></span></label>`).join('')}</fieldset>
  <fieldset><legend>Comments</legend>${segment('allow',['Yes','No'])}</fieldset>
  ${check('featured','Featured','Pin the post to the top of the home page.')}
  </section>
  <details><summary class="between heading">Search engines${icon('chevron-right',14)}</summary><div class="stack">
  ${field('SEO title',dataField('seo'))}${field('Slug',dataField('slug','text','style="font-family:var(--font-mono)"'))}${field('Canonical URL',dataField('canonical','url'))}</div></details>
  </aside></div>
  <footer class="save"><span id="saved" class="small meta">All changes saved</span><div class="row">${btn('cancelEdit','Cancel','ghost','hidden')}<button class="primary" disabled id="save" data-tip="${shortcut}S">Save changes</button></div></footer>
  </form>`)
  $('#editor').onsubmit=e=>{e.preventDefault();saveRecord()}
  $('#editor').oninput=e=>{
    const el=e.target
    if(el.id==='article'){
      draft.body=el.innerHTML;draft.words=el.innerText.trim().split(/\s+/).filter(Boolean).length;$('#words').textContent=draft.words
    }else if(el.name){
      draft[el.name]=el.type==='checkbox'?el.checked:el.value
      if(el.id==='excerpt')$('#counter').textContent=el.value.length+' / 500'
      if(el.required)validate(el.name)
    }
    dirty()
  }
  $('.richbar').onmousedown=e=>e.preventDefault()
  $('#article').onpaste=e=>{e.preventDefault();document.execCommand('insertText',false,e.clipboardData.getData('text/plain'))}
  $('#article').ondrop=e=>e.preventDefault()
  $('#tagInput').onfocus=tagMenu
  $('#tagInput').oninput=tagMenu
  $('#tagInput').onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();if(e.target.value.trim())addTag(e.target.value.trim())}}
  $('#coverFile').onchange=async e=>{
    const file=e.target.files[0]
    if(!file)return
    const img=new Image();img.src=URL.createObjectURL(file)
    try {await img.decode()}catch{return toast('Choose an image file.')}
    if(file.size>2048*1024||img.width<640||Math.abs(img.width/img.height-16/9)>.02)return toast('Check the size and aspect ratio of this cover.')
    draft.cover=img.src;draft.filename=file.name;draft.fileinfo=`${Math.round(file.size/1024)} KB · ${img.width} × ${img.height}`
    updateCover()
  }
}
function reviewer(){
  return person(draft.reviewer)+`<span class="small meta clip">${draft.reviewer==='Minh Nguyen'?'editor':slugify(draft.reviewer)}@example.com</span><span class="end"></span>${icon('chevron-down',14)}`
}
function dirty(){
  const changed=baseline!==JSON.stringify(draft)
  $('#saved').innerHTML=changed?'<span class="row muted">'+dot('In review')+'Unsaved changes</span>':'All changes saved'
  $('[data-do=cancelEdit]').hidden=!changed
  $('#save').disabled=!changed
}
function validate(k){
  const invalid=!draft[k].trim()
  $('[name='+k+']').setAttribute('aria-invalid',invalid)
  $('#'+k+'Error').hidden=!invalid
  return !invalid
}
function saveRecord(publish=false){
  if(!validate('title')||!validate('excerpt'))return $('[aria-invalid=true]').focus()
  if(!$('#editor').reportValidity())return
  if(!draft.slug)draft.slug=slugify(draft.title)
  if(publish){draft.published=true;draft.date='2026-12-12';draft.time='08:00'}
  Object.assign(current,draft)
  if(screenName==='new-post'){posts.unshift(current);nextId++;resetList();go('edit/'+current.id)}
  else {baseline=JSON.stringify(draft);dirty();$('h1',main).textContent='Edit '+current.title;$('.breadcrumb .clip').textContent=current.title}
  if(publish)render()
  toast(publish?'Post published':'Changes saved')
}
function updateCover(){$('.cover').innerHTML=cover();dirty();icons()}
function tagMenu(){
  const input=$('#tagInput'),v=input.value.trim()
  const choices=['Rust','Laravel','WebAssembly','Releases','Deployment'].filter(t=>!draft.tags.includes(t)&&t.toLowerCase().includes(v.toLowerCase()))
  const create=v||'rust-1-92'
  showPopup(input,choices.map(t=>btn('addTag',t,'menuitem')).join('')+btn('addTag',`Create "${html(create)}"`,'menuitem',`data-value="${html(create)}"`),'taglist',false,true)
}
function addTag(v){
  if(!draft.tags.includes(v))draft.tags.push(v)
  $('#tags').innerHTML=tags();$('#tagInput').value='';hidePopup();dirty();icons()
}
Object.assign(handlers,{
  set(el,k,v){draft[k]=v;$$('button',el.parentNode).forEach(b=>b.setAttribute('aria-pressed',el===b));dirty()},
  clearField(el,key){draft[key]='';$('[name='+key+']').value='';dirty()},
  reviewer:el=>menu(el,authors.map(v=>[v,'review:'+v,'user'])),
  review(el,v){draft.reviewer=v;$('[data-do=reviewer]').innerHTML=reviewer();icons();dirty()},
  dropTag(el,i){draft.tags.splice(i,1);$('#tags').innerHTML=tags();icons();dirty()},
  addTag:el=>addTag(el.dataset.value||el.textContent),
  replace:()=>$('#coverFile').click(),removeCover(){draft.cover='';updateCover()},
  cancelEdit(){const scroll=main.scrollTop;render();main.scrollTop=scroll},
  publishDraft:()=>saveRecord(true),
  format(el,cmd){
    const article=$('#article')
    article.focus()
    if(cmd==='createLink'){
      const sel=window.getSelection(),range=sel.rangeCount?sel.getRangeAt(0).cloneRange():null
      return formDialog('Insert link',field('URL','<input class="control" name="url" type="url" required placeholder="https://" pattern="https?://.+">'),'Insert',data=>{
        article.focus();if(range){sel.removeAllRanges();sel.addRange(range)}
        document.execCommand('createLink',false,data.get('url'))
      })
    }
    document.execCommand(cmd,false,cmd==='formatBlock'?(document.queryCommandValue(cmd)==='pre'?'p':'pre'):null)
  },
  recordMenu:el=>menu(el,[...(main.clientWidth<=600?[['Preview','go:preview:'+current.id],['View','go:view:'+current.id],['Discussion','go:discussion:'+current.id]]:[]),['Change author','changeAuthor','user'],['Duplicate','duplicate:'+current.id,'copy'],null,['Delete','delete:'+current.id,'trash-2']]),
  changeAuthor(){formDialog('Change author',field('Author',select('author',authors,current.author)),'Change author',data=>{current.author=data.get('author');if($('#editor')){draft.author=current.author;$('.fields .person').outerHTML=person(current.author);dirty()}else render()})},
  async copy(){
    try {await navigator.clipboard.writeText(current.slug)}
    catch {const input=document.createElement('textarea');input.value=current.slug;document.body.append(input);input.select();const ok=document.execCommand('copy');input.remove();if(!ok)return toast('Select the slug to copy it.')}
    toast('Copied to the clipboard')
  }
})

const readerNotes=[
 ['Arjun Mehta','Great write-up. We hit the same issue last month and ended up with almost the same fix.'],
 ['Hoa Ngo','Bookmarked. Sending it to the whole team.'],
 ['Grace Lim','How does this compare with what the previous release did?'],
 ['Duc Ho','The example made it much easier to see what changed.'],
 ['Linh Tran','We tried this on a small service first. It saved us a lot of time.']
]
function activity(){
  return `<section class="activity"><h3>Activity</h3>${[['Minh Nguyen moved the post to Ready','08:00'],['An Pham edited the excerpt','Yesterday'],['Bao Le created the post','Dec 4']].map(([event,time])=>`<div class="row small"><span class="dot"></span>${event}<span class="end xs meta">${time}</span></div>`).join('')}<a href="#activity" class="link">View in the activity log${icon('arrow-right',14)}</a></section>`
}
function properties(p){
  const groups={
    Details:{Author:p.author,Stage:statusLabel(p.stage),Tags:p.tags.map(t=>`<span class="tag xs">${html(t.toLowerCase())}</span>`).join(' '),Published:p.published?'Yes':'No',Visibility:p.visibility||'Public'},
    Publishing:{'Published at':dateLabel(p.date)+(p.time?', '+p.time:''),'Expires on':dateLabel(p.expires)||'Never','Reading time':(p.minutes??4)+' min'},
    'Search engines':{'SEO title':html(p.seo??p.title+' | '+tenant),Slug:`<div class="row"><span class="mono clip" title="${html(p.slug)}">${html(p.slug)}</span>${ib('copy','copy','Copy slug','ghost tiny icon copy')}</div>`,'Canonical URL':html(p.canonical||'Written here')},
    Record:{Fee:p.fee?money(p.fee):'No fee',Created:p.created,Updated:'Dec 11, 2026',Words:p.words??27}
  }
  return `<aside class="properties details">${Object.entries(groups).map(([group,values])=>`<section><h3 class="xs muted">${group}</h3><dl>${Object.entries(values).map(([key,val])=>`<div class="property small"><dt class="muted">${key}</dt><dd>${val}</dd></div>`).join('')}</dl></section>`).join('')}</aside>`
}
function viewPage(p,mode){
  const article=`<article class="prose"><p class="muted">${html(p.excerpt)}</p>${p.cover?`<img class="hero" src="${p.cover}" alt="Cover for ${html(p.title)}">`:''}${p.body}</article>`
  const comments=`<section class="comments"><h3>Comments <span class="count">${p.comments}</span></h3>${readerNotes.slice(0,p.comments).map(([name,text],i)=>`<div class="comment">${avatar(name)}<div><div class="row label">${name}<span class="xs meta">Dec ${12-i}, 2026</span></div><p>${text}</p></div></div>`).join('')}</section>`
  const detail=mode==='Tags'?`<h2>Tags</h2><div class="row wrap">${p.tags.map(v=>`<span class="tag xs">${html(v)}</span>`).join('')}<a class="link" href="#edit/${p.id}">Edit tags</a></div>`:mode==='SEO preview'?`<h2>${html(p.seo||p.title+' | '+tenant)}</h2><span class="mono muted">/posts/${html(p.slug)}</span><p>${html(p.excerpt)}</p>`:mode==='Comments'?comments:mode==='Preview'?article:article+comments+activity()
  return `<div class="columns"><div class="primary-col"><div class="measure reading">${detail}</div></div>${properties(p)}</div>`
}

