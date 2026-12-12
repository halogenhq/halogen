let pendingCount=40,commentTab='Pending'
const comments=[0,1,0,2,3].map((i,j)=>({name:readerNotes[i][0],text:readerNotes[j<3?1:2][1],status:'Pending'}))
const daily=[1,2,1,0,2,1,1,2,1,2,0,1,2,1,2,1,2,1,0,2,1,2,2,1,0,2,1,2,1,1]
const sections=[['Tutorials',12],['News',6],['Opinion',2]]
const days=daily.map((n,i)=>[new Date(2026,10,13+i).toLocaleDateString('en-US',{day:'numeric',month:'short'}),n])
const defaultRange={start:'2026-11-12',end:'2026-12-12',section:'Every section'}
let range={...defaultRange}
const shortDate=v=>dateLabel(v).split(',')[0]
function rangeButton(){
  return btn('range',icon('calendar')+`<span class="clip">${shortDate(range.start)} – ${shortDate(range.end)} · ${range.section}</span>`)
}
function chartSeries(){
  return days.filter(([d],i)=>{let key=new Date(Date.UTC(2026,10,13+i)).toISOString().slice(0,10);return key>=range.start&&key<=range.end})
}
function chartSections(){return sections.filter(([s])=>range.section==='Every section'||range.section===s)}
function lineChart(spark=false){
  const w=spark?96:536,h=spark?28:168,series=chartSeries()
  const points=series.map(([d,n],i)=>[2+i*(w-5)/Math.max(1,series.length-1),h-2-n*(h-5)/(spark?2:4)])
  const [x,y]=points.at(-1)||[0,0]
  const line=`<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none" aria-hidden="true"><polyline points="${points.join(' ')}" stroke="var(--chart-1)" stroke-width="1.5" vector-effect="non-scaling-stroke" fill="none"/>${spark?`<circle cx="${x}" cy="${y}" r="2" fill="var(--chart-1)"/>`:''}</svg>`
  if(spark)return line
  return `<figure class="chart xs meta">${[4,3,2,1,0].map(n=>`<div class="gridline" style="top:${3+(4-n)*163/4}px"><span>${n}</span></div>`).join('')}
  ${line}
  ${series.map(([date,n],i)=>{
    const tip=`${date} · ${n} subscriber${n===1?'':'s'}`
    return `<div class="point" role="img" aria-label="${tip}" tabindex="0" data-tip="${tip}" style="left:${points[i][0]*100/w}%;width:${100/Math.max(series.length,2)}%"><span style="top:${points[i][1]}px"></span></div>${i%7?'':`<span class="axis" style="left:${points[i][0]*100/w}%">${date}</span>`}`
  }).join('')}</figure>`
}
function stats(){
  const total=chartSeries().reduce((s,[d,n])=>s+n,0)
  const items=[['New subscribers',total,chartSeries().length===30?'<span class="positive">+12 %</span> vs the previous 30 days':shortDate(range.start)+' – '+shortDate(range.end)],['Pending comments',pendingCount,'Across all posts'],['Upcoming meetups',3,'Next on Dec 18'],['Fees this month',money(18500000),''],['Highest fee',money(4000000),'Bao Le']]
  return `<div class="stats">${items.map(([label,v,note],i)=>`<div><div class="label muted">${label}</div><div class="stat between">${v}${!i?lineChart(true):''}</div><div class="xs meta">${note}</div></div>`).join('')}</div>`
}
function charts(){
  return `<div class="charts">${['New subscribers','Published posts by section'].map((title,i)=>`<section>
  <div class="between"><h2 class="heading">${title}</h2>${btn('showData:'+i,'Show the data','tiny ghost xs')}</div><div class="muted xs">${i?range.section:`Daily, last ${chartSeries().length} days`}</div>
  ${i?`<figure class="bar-chart stack small">${chartSections().map(([name,n])=>`<div class="row"><span>${name}</span><div class="bar" style="width:calc((100% - 144px) * ${n} / 12)"></div><span class="muted">${n}</span></div>`).join('')}</figure>`:lineChart()}</section>`).join('')}</div>`
}
function commentTable(){
  const entries=comments.map((c,i)=>c.status!==commentTab?'':`<tr><td><div>${c.name}</div><div class="small muted clip">${c.name.toLowerCase().replace(' ','.')}@example.net</div></td><td class="clip" title="${c.text}">${c.text}</td><td>${statusLabel(c.status)}</td><td class="small muted">${i+2} hours ago<div class="moderate row">${c.status!=='Approved'?btn('moderate:'+i+':Approved','Approve'):''}${c.status!=='Spam'?btn('moderate:'+i+':Spam','Mark as spam'):''}</div></td></tr>`).join('')
  return `<section class="pending"><div class="between wrap"><h2 class="heading">Pending comments</h2>${tabs([['Pending',pendingCount],['Approved'],['Spam']],commentTab,'commentTab')}</div>
  <div class="comment-scroll"><table aria-label="${commentTab} comments"><thead><tr><th>Author</th><th>Comment</th><th>Status</th><th>Received</th></tr></thead><tbody>${entries}</tbody></table></div>
  ${entries?'':`<p class="muted small">No ${commentTab.toLowerCase()} comments.</p>`}
  ${screenName==='dashboard'?`<a class="link" href="#comments">View all comments${icon('arrow-right',14)}</a>`:''}</section>`
}
function meetup(){
  return `<section class="meetup"><h2 class="heading">Next meetup</h2><h2>WebAssembly beyond the browser</h2>
  <div class="row muted small">${icon('calendar',14)}Thursday, Dec 18, 2026, 18:30</div>
  <div class="row muted small">${icon('map-pin',14)}The Forge Loft</div>${statusLabel('In person')}
  <a class="link" href="https://maps.google.com/?q=21.0245,105.8532" target="_blank" rel="noopener">Open the map at 21.0245, 105.8532${icon('arrow-up-right',14)}</a>
  <a class="link" href="#calendar">See the month on the Calendar${icon('arrow-up-right',14)}</a></section>`
}
function dashboard(){
  main.innerHTML=header('Dashboard',rangeButton())+`<div class="dashboard stack">${stats()}${charts()}<div class="bottom">${commentTable()}${meetup()}</div></div>`
}
function auxiliary(){
  const key=screenName,name=navNames.find(n=>slugify(n)===key)||({'profile':'Profile','style-guide':'Style guide','contributor-portal':'Contributor portal'})[key]||'Posts'
  const links=items=>items.map(v=>`<a href="#posts" data-do="find" data-value="${html(v)}" class="link">${html(v)}${icon('arrow-right',14)}</a>`).join('')
  const pages={
    activity:activity(),comments:commentTable(),meetups:meetup(),venues:meetup(),
    calendar:`<h2>December 2026</h2><div class="calendar">${['Mon','Tue','Wed','Thu','Fri','Sat','Sun','',...Array.from({length:31},(_,i)=>i+1)].map(d=>d===18?'<a href="#meetups" class="primary">18</a>':`<span>${d}</span>`).join('')}</div>${meetup()}`,
    categories:links(categories),tags:links(topics),issues:links(posts.slice(0,8).map(p=>p.title)),
    staff:authors.map(person).join(''),profile:`${person('Minh Nguyen')}<p>Editor · editor@example.com</p>`,
    overview:stats()+charts(),analytics:charts(),subscribers:charts(),
    media:`<a href="#view/60"><img class="hero" src="cover.svg" alt="Rust 1.92 in practice">rust-release.jpg</a>`,
    redirects:'<p>Renamed posts keep their old /posts/ links.</p><a class="link" href="#posts">View posts</a>',
    'style-guide':`<h2>Publishing stages</h2>${stages.map(statusLabel).join('')}<a class="link" href="#edit/60">Edit Rust 1.92 in practice</a>`,
    'contributor-portal':`<a class="link" href="#new-post">New post</a>${links(posts.slice(0,4).map(p=>p.title))}`
  }
  main.innerHTML=header(name)+`<div class="aux stack">${pages[key]||links(['Rust'])}</div>`
}
Object.assign(handlers,{
  find(el){resetList();if(categories.includes(el.dataset.value))filters.category=[el.dataset.value];else searchText=el.dataset.value},
  range(el){
    showPopup(el,`<form class="stack" id="range">
    ${field('Days from',`<input type="date" class="control" name="start" required value="${range.start}">`)}
    ${field('To',`<input type="date" class="control" name="end" required value="${range.end}">`)}
    ${field('Section',select('section',['Every section',...categories],range.section),'short')}
    <div class="between">${btn('rangeReset','Reset')}<button class="primary sm">Apply</button></div></form>`,'filters')
    $('#range').onsubmit=e=>{e.preventDefault();const data=Object.fromEntries(new FormData(e.target));if(data.start>data.end)return toast('Choose an end date after the start date.');range=data;render()}
  },
  rangeReset(){range={...defaultRange};render()},
  showData(el,i){
    const data=+i?chartSections():chartSeries()
    const title=+i?'Published posts by section':'New subscribers'
    openDialog(`<div class="dialogbody"><h2 id="dialogTitle">${title}</h2>${ib('close','x','Close','ghost sm icon close')}<table class="data"><thead><tr><th>${+i?'Section':'Date'}</th><th>${+i?'Posts':'Subscribers'}</th></tr></thead><tbody>${data.map(([label,n])=>`<tr><td>${label}</td><td>${n}</td></tr>`).join('')}</tbody></table></div>`)
  },
  commentTab(el,v){commentTab=v;$('.pending').outerHTML=commentTable();icons();$('.pending .active').focus()},
  moderate(el,i,v){if(comments[i].status==='Pending')pendingCount--;comments[i].status=v;$('.pending').outerHTML=commentTable();if($('.stats'))$('.stats').outerHTML=stats();renderSidebar();icons();toast(v==='Spam'?'Comment marked as spam':'Comment approved')}
})

