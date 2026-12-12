const authors=['Bao Le','Minh Nguyen','An Pham']
const categories=['News','Opinion','Tutorials'], stages=['Pitch','Draft','In review','Ready']
const firstPage=[
  ['The case for zero-downtime deploys','Why The Forge thinks zero-downtime deploys deserve your attention',58],
  ['The case for Laravel for Rust','Why The Forge thinks Laravel for Rust deserves your attention',50],
  ['WebAssembly components: what changed','The differences that matter in WebAssembly components',42],
  ['Lessons from a year of zero-downtime deploys','Twelve months of zero-downtime deploys in production',34],
  ['Lessons from a year of Laravel for Rust','Twelve months of Laravel for Rust in production',26],
  ['A field guide to WebAssembly components','Everything a working team needs to know about WebAssembly components',18],
  ['Zero-downtime deploys in practice','What changes when zero-downtime deploys meets a real codebase',10],
  ['Laravel for Rust in practice','What changes when Laravel for Rust meets a real codebase',2],
  ['The case for supply-chain security','Why The Forge thinks supply-chain security deserves your attention',55],
  ['Query planning: what changed','The differences that matter in query planning',47],
  ['Rust 1.92 in practice',"What changes when Rust 1.92 meets a real codebase, and what doesn't.",60]
]
const topics=['event sourcing','Postgres indexing','query planning','supply-chain security','Rust 1.92','WebAssembly components','Laravel for Rust','zero-downtime deploys','memory profiling','cache invalidation']
for(let id=59;id>0;id--){
  if(firstPage.some(p=>p[2]===id))continue
  let i=firstPage.length-11,topic=topics[i%10]
  firstPage.push([['Getting started with ','A closer look at ','What we learned about ','Practical tips for ','Production notes on '][Math.floor(i/10)]+topic,`How our newsroom uses ${topic} in a working codebase`,id])
}
let posts=firstPage.map(([title,excerpt,id],i)=>({
  id,title,excerpt,slug:slugify(title),stage:i<8?'Draft':i<10?'In review':i===10?'Ready':stages[i%4],
  author:i<8?authors[0]:i<10?authors[1]:i===10?authors[2]:authors[i%3],
  category:i<10?['Opinion','News','Tutorials','Opinion','News','Tutorials','Opinion','News','News','Tutorials'][i]:categories[(i+2)%3],published:i===10,fee:[1,8].includes(i)?1500000:0,
  comments:i===10?5:[2,0,4,1,3,5][i%6],created:`Dec ${i===10?4:Math.max(1,11-i%11)}, 2026`,
  tags:i===10?['Rust']:[],cover:'cover.svg',date:i===10?'2026-12-12':'',time:i===10?'08:00':'',
  body:`<p>${html(excerpt)}</p><h2>Where to start</h2><p>Begin with the smallest change that teaches you something about ${i===10?'Rust 1.92':topics[i%10]}.</p>`
}))
let nextId=61, tab='All', searchText='', filters={}, sortKey='', ascending=true, page=1, perPage=10
const selected=new Set(), hiddenCols=new Set()
const columns=['Title','ID','Slug','Stage','Author','Category','Published','Published at','Expires on','Fee','Comments','Cover','Created']
const sizes=[408,56,228,108,136,104,100,120,112,132,104,76,126]
const sortKeys=['title','id','slug','stage','author','category','published','date','expires','fee','comments','','created']
const dateLabel=v=>v?new Date(v+'T12:00:00').toLocaleDateString('en-US',{month:'short',day:'numeric',year:'numeric'}):''
const money=v=>Number(v).toLocaleString('vi-VN')+' ₫'
const matches=(p,q)=>[p.title,p.author,p.slug,p.id,p.excerpt].some(v=>String(v).toLowerCase().includes(q.trim().toLowerCase()))
function listData(){
  const rows=posts.filter(p=>(tab==='All'||tab==='Scheduled'&&p.scheduled)&&matches(p,searchText)&&Object.entries(filters).every(([k,v])=>v.includes(k==='published'?(p.published?'Yes':'No'):p[k])))
  if(sortKey)rows.sort((a,b)=>(ascending?1:-1)*String(a[sortKey]??'').localeCompare(String(b[sortKey]??''),'en',{numeric:true}))
  return rows
}
function widget(){
  return `<section class="week between"><div><div class="label muted">Published per week</div><div class="row"><span class="big">6</span><span class="small meta">this week</span></div></div>
  <figure><div class="bars">${[3,5,4,6,2,7,5,4,6,8,5,6].map((n,i)=>{
    const tip=`Week of ${new Date(2026,11,8-7*(11-i)).toLocaleDateString('en-US',{day:'numeric',month:'short'})}: ${n} posts`
    return `<span tabindex="0" role="img" aria-label="${tip}" data-tip="${tip}" style="height:${n*12.5}%"></span>`
  }).join('')}</div><figcaption class="between meta xs"><span>12 weeks ago</span>This week</figcaption></figure></section>`
}
function tabs(names,active,action){
  return `<div class="tabs">${names.map(([name,count])=>btn(action+':'+name,name+(count!=null?`<span class="count">${count}</span>`:''),name===active?'active':'',`aria-pressed="${name===active}"`)).join('')}</div>`
}
function toolbar(rows){
  if(selected.size)return `<section class="viewbar bulk">
  <div class="row"><label class="row label"><input type="checkbox" id="bulk" checked>${selected.size} selected</label>
  ${btn('all','Select all '+rows.length)}${btn('clear','Clear')}</div>
  <div class="row">${['Publish','Move to category','Delete'].map((v,i)=>btn(['publish','move','delete'][i],v,'secondary sm'+(i===2?' destructive':''))).join('')}</div></section>`
  const count=Object.keys(filters).length
  return `<section class="viewbar tools">
    ${tabs([['All',posts.length],['Needs review',0],['Scheduled',posts.filter(p=>p.scheduled).length]],tab,'tab')}
    <div class="row functions">
    <label class="box query">${icon('search',14)}<input id="query" type="search" value="${html(searchText)}" aria-label="Search posts" placeholder="Search text, author, slug or ID"></label>
    ${btn('filter',icon('filter')+`<span class="tool-text">Filter${count?' · '+count:''}</span>`,'ghost sm',count?'aria-label="Filter · '+count+'"':'aria-label="Filter"')}
    ${btn('display',icon('sliders-horizontal')+'<span class="tool-text">Display</span>','ghost sm','aria-label="Display"')}
    ${ib('exportMenu','ellipsis','Table actions')}</div></section>
    ${count?`<div class="chips row">${Object.entries(filters).map(([key,values])=>`<div class="joined xs row"><span>${key[0].toUpperCase()+key.slice(1)}</span><span class="meta">is</span><span class="row">${key==='stage'?dot(values[0]):''}${values.join(', ')}</span>${ib('removeFilter:'+key,'x','Remove '+key+' filter','tiny ghost icon')}</div>`).join('')}${btn('resetFilters','Clear','ghost tiny xs')}</div>`:''}`
}
function cells(p){
  return [`<a class="clip" href="#view/${p.id}" title="${html(p.title)}">${html(p.title)}</a><div class="clip small muted" title="${html(p.excerpt)}">${html(p.excerpt)}</div>`,
    `<span class="mono meta">${p.id}</span>`,`<div class="mono muted clip" title="${html(p.slug)}">${html(p.slug)}</div>`,
    statusLabel(p.stage),person(p.author),p.category,p.published?'Yes':'<span class="muted small">No</span>',
    `<span class="muted small">${dateLabel(p.date)}</span>`,`<span class="meta small">${dateLabel(p.expires)||'Never'}</span>`,
    p.fee?money(p.fee):'<span class="meta small">No fee</span>',`<span class="small ${p.comments?'':'meta'}">${p.comments}</span>`,
    p.cover?`<img class="thumb" alt="" src="${p.cover}">`:'',`<span class="small muted">${p.created}</span>`]
}
const pick=p=>`<label class="pick"><input type="checkbox" aria-label="Select ${html(p.title)}" data-pick="${p.id}" ${selected.has(p.id)?'checked':''}></label>`
const rowActions=p=>`<div class="row rowactions">${btn('publish:'+p.id,'Publish','ghost sm publish') }${ib('row:'+p.id,'ellipsis','Actions for '+p.title)}</div>`
function table(rows){
  const cols=columns.map((c,i)=>i).filter(i=>!hiddenCols.has(i))
  const group=cols.filter(i=>i>=6).length
  const width=cols.reduce((n,i)=>n+sizes[i],152)
  return `<div class="scroll" role="region" aria-label="Posts table" tabindex="0"><table class="posts" aria-label="Posts" style="width:max(100%,calc(${width}px - var(--narrow,0px)))">
  <colgroup><col style="width:40px">${cols.map(i=>`<col ${i?`style="width:${sizes[i]}px"`:''}>`).join('')}<col style="width:112px"></colgroup>
  <thead>${group?`<tr class="publishing"><td colspan="${cols.length-group+1}"></td><th scope="colgroup" colspan="${group}">Publishing</th><td class="pin"></td></tr>`:''}
  <tr><th><label class="pick"><input id="pageCheck" type="checkbox" aria-label="Select this page"></label></th>${cols.map(i=>{
    let k=sortKeys[i],sorted=k&&sortKey===k
    return `<th scope="col" class="col${i}" ${sorted?`aria-sort="${ascending?'ascending':'descending'}"`:''}>${k?btn('sort:'+k,columns[i]+icon(sorted?(ascending?'arrow-up':'arrow-down'):'chevrons-up-down',12),'sort xs'):columns[i]}</th>`
  }).join('')}<th class="pin"><span class="sr-only">Actions</span></th></tr></thead><tbody>
  ${rows.map(p=>{const values=cells(p);return `<tr id="view/${p.id}" data-id="${p.id}" class="${selected.has(p.id)?'chosen':''}"><td>${pick(p)}</td>${cols.map(i=>`<td class="col${i}">${values[i]}</td>`).join('')}<td class="pin">${rowActions(p)}</td></tr>`}).join('')}
  </tbody></table></div><div class="postcards">${rows.map(p=>`<article data-id="${p.id}" class="${selected.has(p.id)?'chosen':''}"><div class="row">${pick(p)}<a href="#view/${p.id}" class="grow">${html(p.title)}</a>${ib('row:'+p.id,'ellipsis','Actions for '+p.title)}</div><p class="small muted">${html(p.excerpt)}</p><div class="row small">${statusLabel(p.stage)}${person(p.author)}${btn('publish:'+p.id,'Publish','ghost sm end')}</div></article>`).join('')}</div>`
}
function pagination(n){
  const total=Math.ceil(n/perPage), pages=[]
  for(let i=1;i<=total;i++)if(total<6||i===1||i===total||Math.abs(i-Math.max(2,Math.min(total-1,page)))<=1)pages.push(i)
  return `<footer class="pagination small muted"><span>${(page-1)*perPage+1}–${Math.min(n,page*perPage)} of ${n}</span>
    <div class="row">${select('limit',[10,20,30,60].map(n=>n+' per page'),perPage+' per page','Rows per page')}
    ${btn('page:'+(page-1),icon('chevron-left'),'ghost sm icon',`aria-label="Previous page" ${page===1?'disabled':''}`)}
    ${pages.map((v,i)=>(v-pages[i-1]>1?'<span class="meta">…</span>':'')+btn('page:'+v,v,'ghost sm icon',v===page?'aria-current="page"':'')).join('')}
    ${btn('page:'+(page+1),icon('chevron-right'),'ghost sm icon',`aria-label="Next page" ${page===total?'disabled':''}`)}</div></footer>`
}
function empty(){
  let review=tab==='Needs review'
  return `<section class="empty stack">${icon('inbox')}<strong>${review?'No posts need review.':tab==='Scheduled'?'No scheduled posts.':'No matching posts.'}</strong>
  <p class="small muted">${review?'Posts appear here when a writer sends them to review.':tab==='Scheduled'?'Posts appear here when you schedule them.':'Try a different search or clear the filters.'}</p>${btn('reset','View all posts','secondary sm')}</section>`
}
function renderPosts(){
  main.innerHTML=header('Posts',ib('more','ellipsis','More actions')+btn('go:new-post',icon('plus')+'<span class="wide">New post</span>','primary sm','aria-label="New post"'),'Newsroom')+widget()+'<div id="list"></div>'
  refresh()
}
function refresh(onlyTable=false){
  const rows=listData(), list=$('#list')
  if(!list)return
  page=Math.min(page,Math.ceil(rows.length/perPage)||1)
  const visible=rows.slice((page-1)*perPage,page*perPage)
  const left=$('.scroll')?.scrollLeft||0
  if(!onlyTable)list.innerHTML=toolbar(rows)+'<div id="results"></div>'
  $('#results').innerHTML=rows.length?table(visible)+pagination(rows.length):empty()
  const bulk=$('#bulk')
  if(bulk)bulk.indeterminate=selected.size<rows.length
  if(rows.length){
    const count=visible.filter(p=>selected.has(p.id)).length, check=$('#pageCheck')
    check.checked=count===visible.length;check.indeterminate=!!count&&!check.checked
    const scroll=$('.scroll')
    scroll.onscroll=()=>scroll.classList.toggle('scrolled',scroll.scrollLeft>0)
    scroll.scrollLeft=left;scroll.onscroll()
  }
  icons()
}
function resetList(){tab='All';filters={};searchText='';selected.clear();page=1;refresh()}
main.addEventListener('input',e=>{
  if(e.target.id==='query'){searchText=e.target.value;page=1;refresh(true)}
})
main.addEventListener('change',e=>{
  const el=e.target
  if(el.name==='limit'){perPage=parseInt(el.value);page=1;refresh()}
  if(el.dataset.pick||['bulk','pageCheck'].includes(el.id)){
    const selector=el.dataset.pick?`${el.closest('article')?'.postcards':'.posts'} [data-pick="${el.dataset.pick}"]`:'#'+el.id
    if(el.id==='bulk')selected.clear()
    else (el.dataset.pick?[+el.dataset.pick]:$$('.posts [data-pick]').map(c=>+c.dataset.pick)).forEach(id=>el.checked?selected.add(id):selected.delete(id))
    refresh()
    $(selector)?.focus({preventScroll:true})
  }
})
main.addEventListener('click',e=>{
  const row=e.target.closest('[data-id]')
  if(row&&!e.target.closest('a,button,label,input,.pin')&&!window.getSelection().toString())go('view/'+row.dataset.id)
})
function filterMenu(el){
  const s=filters.stage||[]
  showPopup(el,`<form id="filters" class="stack">
    <div class="field"><span class="label" id="filterStage">Stage</span>${btn('stageList',`<span class="grow clip">${s.join(', ')||'Any stage'}</span>${icon('chevron-down',14)}`,'control','data-stay aria-expanded="false" aria-describedby="filterStage"')}
    <div id="stageList" hidden>${stages.map(v=>`<label class="menuitem"><input name="stage" type="checkbox" value="${v}" ${s.includes(v)?'checked':''}>${statusLabel(v)}</label>`).join('')}</div></div>
    ${[['Author',authors],['Category',categories],['Published',['Yes','No']]].map(([name,opts])=>field(name,select(name.toLowerCase(),['Any',...opts],filters[name.toLowerCase()]?.[0],name))).join('')}
    <div class="between">${btn('resetFilters','Reset')}${btn('applyFilters','Apply','primary sm')}</div></form>`,'filters')
  $('#stageList').onchange=()=>{$('[data-do=stageList] span').textContent=new FormData($('#filters')).getAll('stage').join(', ')||'Any stage'}
}
function displayMenu(el){
  showPopup(el,`<div class="label">Density</div><div class="segment">${['Comfortable','Compact'].map((d,i)=>btn('density:'+d.toLowerCase(),d,'',`data-stay aria-pressed="${(root.dataset.density||'comfortable')===d.toLowerCase()}"`)).join('')}</div>
  <div class="label">Columns</div>${columns.slice(1).map((name,i)=>`<label class="menuitem"><input type="checkbox" value="${i+1}" ${hiddenCols.has(i+1)?'':'checked'}>${name}</label>`).join('')}`,'display')
  popup.onchange=e=>{e.target.checked?hiddenCols.delete(+e.target.value):hiddenCols.add(+e.target.value);refresh(true)}
}
function exportPosts(){
  const csv=[columns,...listData().map(p=>sortKeys.map(k=>p[k]??''))].map(row=>row.map(v=>'"'+String(v).replaceAll('"','""')+'"').join(',')).join('\r\n')
  const a=document.createElement('a')
  a.href=URL.createObjectURL(new Blob([csv],{type:'text/csv'}));a.download='posts.csv';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000)
}
Object.assign(handlers,{
  tab(el,t){tab=t;page=1;refresh();$('.tabs .active').focus()},
  page(el,n){page=+n;refresh();$('.pagination [aria-current]')?.focus()},
  sort(el,k){ascending=k===sortKey?!ascending:true;sortKey=k;refresh(true);$('[aria-sort] button').focus()},
  all(){listData().forEach(p=>selected.add(p.id));refresh()},
  clear(){selected.clear();refresh()},
  reset:resetList,
  filter:filterMenu,display:displayMenu,
  density(el,v){root.dataset.density=v;$$('button',el.parentNode).forEach(b=>b.setAttribute('aria-pressed',el===b))},
  stageList(el){let s=$('#stageList');s.hidden=!s.hidden;el.setAttribute('aria-expanded',!s.hidden)},
  applyFilters(){const f=new FormData($('#filters'));filters={};for(const key of new Set(f.keys()))if(f.get(key)!=='Any')filters[key]=f.getAll(key);page=1;refresh()},
  removeFilter(el,key){delete filters[key];page=1;refresh()},
  resetFilters(){filters={};page=1;refresh()},
  exportMenu:el=>menu(el,[...($('[data-do=display]').offsetWidth?[]:[['Display','display','sliders-horizontal']]),['Export','export','download']]),export:exportPosts,
  more:el=>menu(el,[['Import','import','upload'],['Sync partner feed','sync','refresh-cw']]),
  row:(el,id)=>menu(el,[['View','go:view:'+id,'eye'],['Edit','go:edit:'+id,'pencil'],['Duplicate','duplicate:'+id,'copy'],null,['Delete','delete:'+id,'trash-2']]),
  move:el=>menu(el,categories.map(c=>[c,'category:'+c])),
  category(el,c){posts.filter(p=>selected.has(p.id)).forEach(p=>p.category=c);selected.clear();refresh();toast('Moved to '+c)},
  duplicate(el,id){const source=posts.find(p=>p.id===+id);const copy={...source,id:nextId++,title:source.title+' (copy)',slug:source.slug+'-copy',stage:'Draft',published:false,date:'',time:'',comments:0};posts.unshift(copy);go('edit/'+copy.id);toast('Post duplicated')}
})

