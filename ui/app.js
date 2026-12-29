const paths={power:'M12 2v10M6 5a9 9 0 1 0 12 0',
home:'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
layers:'M2 7l10-5 10 5-10 5z M2 12l10 5 10-5 M2 17l10 5 10-5',
list:'M9 5h12M9 12h12M9 19h12M3 5h1M3 12h1M3 19h1',
test:'M9 3h6M10 3v7L4 19q-1 2 2 2h12q3 0 2-2l-6-9V3M7 15h10',
pulse:'M2 12h5l3-9 4 18 3-9h5',
update:'M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5',
log:'M3 11a9 9 0 1 1 2 7M3 4v7h6M12 7v6l4 2',
gear:'M10 2h4l1 3 2 1 3-.4 2 3.5-2 2v2l2 2-2 3.5-3-.5-2 1-1 3h-4l-1-3-2-1-3 .5-2-3.5 2-2v-2l-2-2 2-3.5L7 6l2-1z M15.4 12a3.4 3.4 0 1 0-6.8 0 3.4 3.4 0 1 0 6.8 0',
terminal:'M4 5l7 7-7 7M12 19h8',help:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M9 9a3 3 0 1 1 4 3q-1 .5-1 2M12 17v.1',
clock:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 6v6l4 2',
stop:'M5 5h14v14H5z',play:'M6 3l14 9-14 9z',restart:'M20 10a8.5 8.5 0 1 0 0 5M20 4v6h-6',
more:'M5 12h.1M12 12h.1M19 12h.1',game:'M8 6h8q4 0 5 6l1 5q0 5-6 0H8q-6 5-6 0l1-5q1-6 5-6zM6 12h4M8 10v4M15 13h.1M18 11h.1',
globe:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2q-9 10 0 20 9-10 0-20',
video:'M6 5h12q4 0 4 5v4q0 5-4 5H6q-4 0-4-5v-4q0-5 4-5M10 9l5 3-5 3z',
down:'M6 9l6 6 6-6',right:'M4 12h16m-6-6 6 6-6 6',upload:'M12 16V3m-6 6 6-6 6 6M3 15v5h18v-5',
ok:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M8 12l3 3 5-6',x:'M6 6l12 12M6 18 18 6',box:'M3 7l9-5 9 5v10l-9 5-9-5zM3 7l9 5 9-5M12 12v10'}
const $=id=>document.getElementById(id),I=k=>k?'<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="'+(k=='more'?4:1.8)+'" stroke-linecap="round" stroke-linejoin="round"><path d="'+paths[k]+'"/></svg>':'',
B=(t,a,k='',c='',tip='')=>'<button class="'+c+'" data-a="'+a+'" '+(tip?'title="'+tip+'" aria-label="'+tip+'"':'')+'>'+I(k)+t+'</button>',
esc=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;'),
names=['Обзор','Стратегии','Списки','Тестирование','Диагностика','Обновления','Журнал','Настройки'],icons=['home','layers','list','test','pulse','update','log','gear'],files=['list-general-user.txt','list-exclude-user.txt','ipset-exclude-user.txt','ipset-all.txt'];
function toast(t){$('toast').textContent=t;clearTimeout(timer);timer=setTimeout(()=>$('toast').textContent='',2800)}
function popup(t,body){D.innerHTML='<header><h2>'+t+'</h2>'+B('','close','x','ghost icon','Закрыть')+'</header>'+body;if(!D.open)D.showModal()}
function confirmBox(t,body,a,label){popup(t,'<p>'+body+'</p><div class="actions end">'+B('Отмена','close')+B(label,a,'','primary')+'</div>')}
function row(l,r=''){return '<div class="row"><div>'+l+'</div>'+r+'</div>'}
function label(i,t,d=''){return '<div class="flex label">'+I(i)+'<div>'+t+(d?'<small>'+d+'</small>':'')+'</div></div>'}
function select(k,opts,v,title){return '<select aria-label="'+title+'" data-k="'+k+'">'+opts.map((o,i)=>'<option '+(i==v?'selected':'')+'>'+o+'</option>').join('')+'</select>'}
function drop(){return B('<div><h3>Обновить из архива</h3><small>Перетащите архив или <span class="good">выберите файл</span></small></div>','file','upload','drop')}
function wave(){
let c=$('wave');if(!c)return
let w=c.clientWidth,h=c.clientHeight;c.width=w*2;c.height=h*2
let g=c.getContext('2d');g.scale(w/250,h/110)
let glow=g.createRadialGradient(393,108,0,393,108,154);glow.addColorStop(0,'#16e2ab33');glow.addColorStop(1,'#09836700');g.fillStyle=glow;g.fillRect(0,0,500,220)
let grad=g.createLinearGradient(170,0,510,0);['#38e7b300','#21dda574','#7affd8ee','#29c696a6'].forEach((v,i)=>grad.addColorStop(i/3,v))
g.strokeStyle=grad
for(let i=0;i<84;i++){let a=i/83;g.beginPath();g.moveTo(155,120+a*70);g.bezierCurveTo(252,55+a*175,275,215-a*173,344,127-a*20);g.bezierCurveTo(401,51+a*118,419,-38+a*217,515,75+a*83);g.globalAlpha=.32+.5*Math.pow(Math.cos(a*5),4);g.lineWidth=.46;g.stroke()}
}
window.onresize=wave
function render(){
let nav=i=>B('<span>'+names[i]+'</span>','p'+i,icons[i],page==i?'active':'',names[i])
$('side').innerHTML='<div class="brand"><svg viewBox="0 0 34 34"><path fill="#6ceac1" d="M7 3h26l-5 7H2zM18 12h9L15 23H6zM6 25h26l-5 7H1z"/></svg><div>Zapret <span>Manager</span></div></div><nav>'+[0,1,2].map(nav).join('')+'<small>ИНСТРУМЕНТЫ</small>'+[3,4,5,6].map(nav).join('')+'</nav><div class="bottom"><nav>'+nav(7)+'</nav><div class="demo flex">'+I('box')+'<span>Manager 0.4</span></div></div>'
$('wrap').innerHTML='<header><h1>'+names[page]+'</h1><div class="flex">'+B('Все функции','service','layers')+B('','help','help','icon','Справка')+'</div></header>'+(s.strategies||page===6||page===7?[home,()=>'<section>'+row('<h2>Доступные стратегии</h2>',B('Тестирование','p3','test'))+'<input type="search" id="search" placeholder="Поиск стратегии"><div id="choices">'+choices()+'</div></section>',lists,tests,diag,updates,()=>events(),prefs][page]():intro())
wave();count()
}
let page=0,list=0,s={config:{}},timer,archive='',text='',busy=false,chosen='',historyItems=JSON.parse(localStorage.getItem('zmEvents')||'[]')
const D=$('modal'),cmd=['Оригинальное меню','Установить службу','Удалить службы','Проверить состояние','Game Filter','IPSet Filter','Автопроверка обновлений','YouTube WS','Заменить активные фейки','Обновить список IPSet','Обновить hosts','Проверить обновления','Диагностика','Тестирование']
const call=(op,arg='',n=0)=>window.__TAURI__.core.invoke('manager',{op,arg,n})
function log(t){historyItems.unshift([t,new Date().toLocaleString('ru-RU')]);historyItems.length=Math.min(200,historyItems.length);localStorage.setItem('zmEvents',JSON.stringify(historyItems))}
function events(n){return '<section>'+row('<h2>'+(n?'Последние события':'История операций')+'</h2>',n?B('Весь журнал '+I('right'),'p6','','link'):B('Очистить','clear'))+(historyItems.slice(0,n||200).map(([t,d])=>'<div class="row event">'+I('log')+esc(t)+'<time>'+esc(d)+'</time></div>').join('')||'<p class="space">Здесь появятся действия менеджера.</p>')+'</section>'}
function status(){return !s.installed?'Служба не установлена':s.running?'Служба работает':'Служба остановлена'}
function menu(){popup('Все функции',cmd.map((t,i)=>i===0?'':B('<span>'+(i||'↗')+'</span>'+t,'svc'+i,'','ghost menu')).join(''))}
function settings(){return '<section class="settings"><h2>Быстрые настройки</h2>'+[4,5,7,6].map((k,i)=>row(label(['game','globe','video','restart'][i],cmd[k]),B(esc(s.settings[k-4])+I('right'),'svc'+k))).join('')+'</section>'}
function intro(){return '<div class="hero"><canvas id="wave"></canvas><div class="status">Подключите Zapret</div><p>Выберите ZIP релиза Flowseal или оригинальный RAR версии 2.0.0.</p><div class="actions">'+B('Выбрать архив','file','upload','primary')+B('Открыть GitHub','releases','right')+'</div></div><div class="grid"><section><h2>'+status()+'</h2><p>При импорте файлы попадут в новую папку. Существующая служба останется без изменений до переустановки.</p>'+B('Настроить автозапуск','p7','power')+'</section>'+drop()+'</div>'+events(3)}
function home(){return '<div class="hero '+(s.running?'':'off')+'"><canvas id="wave"></canvas><div class="flex status"><i class="dot"></i>'+status()+'</div><div class="flex meta">'+I('box')+'Сборка '+esc(s.config.ver)+(s.installed?' · '+esc(s.strategy||'Стратегия неизвестна'):'')+'</div><div class="actions">'+(s.installed?B(s.running?'Остановить':'Запустить',s.running?'stop':'start',s.running?'stop':'play','primary')+(s.running?B('Перезапустить','restart','restart'):''):B('Установить службу','svc1','play','primary'))+B('Автозапуск'+(s.installed?(s.startMode===2?' · Вкл.':' · Выкл.') : ''),'p7','power')+B('','more','more','icon','Управление службой')+'</div></div>'+(s.installed&&!s.bound?'<section class="space">'+row('Служба Windows привязана к другой папке.',B('Применить сборку','svc1'))+'</section>':'')+'<div class="grid">'+settings()+'<div class="stack"><section><h2>Стратегия службы</h2>'+B(esc(s.strategy||'Выбрать стратегию')+I('down'),'p1','layers','strategy')+B('Тестировать стратегии '+I('right'),'p3','','link')+'</section>'+drop()+'</div></div>'+events(3)}
function choices(){return s.strategies.map((t,i)=>row(label('layers',esc(t)),B(s.bound&&s.strategy===t?'Переустановить':'Установить','use'+i))).join('')}
function updates(){return '<div class="stack"><section>'+row('<h2>Zapret '+esc(s.config.ver)+'</h2>',B('Релизы GitHub','releases','right'))+row(esc(s.config.path),B('Открыть','open'))+(s.config.old?row('Предыдущая сборка '+esc(s.config.old.ver),B('Откатить','rollback')):'')+'</section>'+drop()+'<section>'+[11,9,10].map(k=>row(cmd[k],B('Запустить','svc'+k))).join('')+'</section></div>'}
function lists(){return '<section>'+select('list',files,list,'Список')+'<textarea id="edit" spellcheck="false">'+esc(text)+'</textarea><div class="actions">'+B('Сохранить','save','ok','primary')+B('Убрать повторы','dedup')+B('Перечитать','reload')+'</div><p class="space">Редактируется выбранная сборка. Перед записью сохраняется копия файла. Для применения может потребоваться перезапуск службы.</p></section>'}
function startupPanel(){
 const app=s.login||{},auto=s.startMode===2
 const toggle=(title,id,on)=>'<button type="button" class="toggle '+(on?'on':'')+'" role="switch" aria-checked="'+on+'" aria-label="'+title+'" data-a="'+id+'"></button>'
 const serviceText=s.installed?(auto?'Автоматически при загрузке Windows':s.startMode===4?'Служба отключена в Windows':s.startMode===3?'Вручную · после запуска менеджером':'Режим службы не определён'):'Сначала выберите и установите стратегию'
 const managerText=app.other?'В автозапуске другая копия менеджера':app.enabled?'Окно откроется при входе в вашу учётную запись':'Открывать окно при входе в вашу учётную запись'
 return '<section class="startup"><h2>'+I('power')+'Автозапуск</h2>'+
 row(label('layers','Служба Zapret',serviceText),s.installed?toggle('Автозапуск службы Zapret','toggleSvc',auto):B(s.strategies?'Установить службу':'Выбрать архив',s.strategies?'svc1':'file'))+
 row(label('home','Zapret Manager',managerText),toggle('Открывать менеджер при входе','toggleApp',app.enabled))+
 (app.enabled&&app.blocked?'<p class="amber">Windows отключила запуск менеджера. Откройте «Параметры → Приложения → Автозагрузка» и разрешите Zapret Manager.</p>':'')+
 (s.installed&&!s.bound?'<p class="amber">Служба запущена или установлена из другой папки. Переключатель меняет её режим запуска.</p>':'')+
 '</section>'
}
async function applyStartup(target,on){
 await call(target,on?'on':'off')
 await refresh()
 const note=(target==='login'?'Запуск менеджера при входе':'Автозапуск службы')+(on?' включён':' выключен')
 log(note);toast(note)
}


function prefs(){return '<div class="stack">'+startupPanel()+(!s.strategies?'<section><h2>Подключение Zapret</h2><p>Настройки фильтров появятся после импорта сборки.</p>'+drop()+'</section></div>':settings()+'<section>'+row(status(),B('Управление','more'))+row(cmd[8],B('Заменить','svc8'))+row('Все функции',B('Открыть','service','layers'))+'</section></div>')}
let reports={},params={},pending=null,polling,mode='standard',selected=null
const more=()=>s.more||{files:[],active:[],modes:[]}
function remember(){try{localStorage.setItem('zmReports',JSON.stringify(reports))}catch{toast('Недостаточно места для сохранения отчёта')}}
try{reports=JSON.parse(localStorage.getItem('zmReports')||'{}')}catch{}
function field(t,id,values,current){return '<label class="field">'+esc(t)+'<select id="'+id+'">'+values.map((v,i)=>'<option value="'+i+'" '+(i===current?'selected':'')+'>'+esc(v)+'</option>').join('')+'</select></label>'}
function check(id,title,on=false){return '<label class="item"><input type="checkbox" id="'+id+'" '+(on?'checked':'')+'>'+esc(title)+'</label>'}
function buttons(n,title){return '<div class="actions end">'+B('Отмена','close')+B(title,'go'+n,'','primary')+'</div>'}
function details(out){return '<details><summary>Полный отчёт</summary><pre>'+esc(out)+'</pre></details>'}
function table(out){
 const rows=[]
 for(const l of out.split(/\r?\n/)){
 let m=l.match(/^\s*(.+?\.bat)\s*:\s*(?:HTTP )?OK:\s*(\d+),\s*(?:ERR|FAIL):\s*(\d+),\s*UNSUP:\s*(\d+),\s*(?:Ping OK:\s*(\d+),\s*Fail:\s*(\d+)|BLOCKED:\s*(\d+))/i)
 if(m)rows.push(m)
 }
 let best=out.match(/Best strategy:[ \t]*(.*)/i)?.[1]?.trim()
 if(rows.length>1)rows.sort((a,b)=>Number(b[1]===best)-Number(a[1]===best)||Number(b[2])-Number(a[2])||Number(b[5]||0)-Number(a[5]||0))
 let failed=[...out.matchAll(/\[\d+\/\d+\]\s+([^\r\n]+\.bat)/gi)].map(m=>m[1]).filter(t=>!rows.some(r=>r[1]===t))
 const warnings=out.split(/\r?\n/).filter(l=>l.includes('[WARN]'))
 return (warnings.length?'<p class="amber">Предупреждений: '+warnings.length+'. Часть результатов может отсутствовать. Подробности в полном отчёте.</p>':'')+(best?'<p class="good">Рекомендация теста · '+esc(best)+'</p>':'')+
 (rows.length?'<div class="scroll"><table><tr><th>Стратегия</th><th>OK</th><th>Ошибки</th><th>Не поддерж.</th><th>'+(rows[0][6]?'Ping ✓ / ×':'Блокировки')+'</th><th></th></tr>'+rows.map(r=>{
 let name=r[1].slice(0,-4),i=s.strategies.indexOf(name)
 return '<tr><td class="'+(best===r[1]?'good':'')+'">'+esc(name)+'</td><td>'+r[2]+'</td><td>'+r[3]+'</td><td>'+r[4]+'</td><td>'+(r[7]||r[5]+' / '+r[6])+'</td><td>'+(i>=0?B('Установить','use'+i,'','link'):'')+'</td></tr>'
 }).join('')+'</table></div>':'<p>Нет завершённых измерений. Проверьте полный отчёт.</p>')+
 (failed.length?'<p class="bad">Без результата · '+failed.map(esc).join(', ')+'</p>':'')
}
function checks(out){
 const items=out.split(/\r?\n/).map(l=>l.trim().match(/^\[(OK|ERR|WARN)\]\s*(.*)/)).filter(Boolean)
 if(!items.length)return '<p>Не удалось выделить проверки. Откройте полный отчёт.</p>'
 const groups=[['ERR','Ошибки','bad'],['WARN','Предупреждения','amber'],['OK','Пройдено','good']]
 return '<div class="actions">'+groups.map(([k,t,c])=>'<strong class="'+c+'">'+t+' · '+items.filter(i=>i[1]===k).length+'</strong>').join(' &nbsp; ')+'</div>'+groups.map(([k,t,c])=>items.filter(i=>i[1]===k).map(i=>'<div class="finding '+c+'">'+I(k==='OK'?'ok':'help')+'<span>'+esc(i[2].replace(/^\[(X|\?)\] /,''))+'</span></div>').join('')).join('')
}
function report(n){
 let r=reports[n];if(!r)return ''
 return '<section class="space" id="report"><div class="row"><h2>Последний отчёт</h2>'+B('Удалить','forget'+n,'x','ghost')+'</div><p>'+esc(r.date)+' · '+esc(r.ver)+' · '+esc(r.title)+'</p>'+(r.error?'<p class="bad">'+esc(r.error)+'</p>':'')+(n===13?table(r.out):checks(r.out))+details(r.out)+'</section>'
}
function tests(){
 const list=s.strategies.map((name,i)=>check('pick'+i,name,!selected||selected.includes(name))).join('')
 return '<section><h2>Проверка стратегий</h2><p>Тесты запускаются по очереди. Текущие процессы winws будут остановлены. Возможны разрывы соединения.</p>'+
 (s.installed?'<div class="notice"><p>Для запуска тестов Flowseal требует удалить службу Zapret. Одной остановки недостаточно. После проверки её можно установить из таблицы.</p>'+B('Удалить службы…','svc2')+'</div>':'')+
 field('Тип проверки','testMode',['Стандартный · HTTP, TLS и ping','DPI · зависание TCP на 16–20 КБ'],mode==='dpi'?1:0)+
 '<div class="row"><h3 id="count">Стратегии</h3><div class="actions">'+B('Выбрать все','all','','link')+B('Снять выбор','none','','ghost')+'</div></div><div class="options" id="options">'+list+'</div><div class="actions end">'+B('Запустить проверку','begin13','play','primary')+'</div></section>'+report(13)
}
function diag(){
 return '<section><h2>Проверка системы</h2><p>Проверка служб, драйвера WinDivert, TCP, прокси, VPN, DNS и конфликтующих программ. По умолчанию исправления выключены.</p>'+
 check('tcp','Включить TCP timestamps, если они отключены')+
 check('driver','Удалить зависшую службу WinDivert и при конфликте GoodbyeDPI')+
 check('remove','Удалить найденные конфликтующие службы и WinDivert')+
 check('cache','Закрыть Discord и очистить кэш всех его версий')+
 '<div class="actions end">'+B('Запустить диагностику','begin12','pulse','primary')+'</div></section>'+report(12)
}
const choices4=['disabled','all','tcp','udp'],choices5=['none','any','loaded']
async function prepare(n,strat=''){
 params={value:strat}
 if(n===12||n===13){page=n===12?4:3;render();scrollTo(0,0);return}
 if(n===1&&!strat){page=1;render();return}
 let m=more(),body='',title='Сохранить'
 switch(n){
 case 1:body='<h3>'+esc(strat)+'</h3><p>Служба запустится сразу. Установщик заменит существующую службу Zapret и может включить TCP timestamps.</p>'+check('automatic','Запускать службу при загрузке Windows',!s.installed||s.startMode===2)+'<small>Если снять флажок, после перезагрузки службу можно будет запустить вручную.</small>';title='Установить';break
 case 2:body='<p>Остановить процессы winws и удалить службы Zapret, WinDivert и WinDivert14? Это может повлиять на другие программы. Файлы сборки останутся на месте.</p>';title='Удалить службы';break
 case 3:body='<p>Проверить состояние Zapret, WinDivert и процессов winws?</p>';title='Проверить';break
 case 4:body=field('Режим','opt',['Выключен','TCP + UDP','TCP','UDP'],choices4.indexOf(s.settings[0]))+['tcp','udp'].map(p=>'<label class="field">Порты '+p.toUpperCase()+'<input id="'+p+'" value="'+esc(m[p]).replaceAll('"','&quot;')+'"></label>').join('')+'<small>Например, 1024-65535 или 80,443,8000-8100</small>';break
 case 5:body=field('Фильтр адресов','opt',['none · выключен','any · все адреса','loaded · адреса из списка'],choices5.indexOf(s.settings[1]))+'<p>Режим any затронет все адреса. Предыдущий загруженный список сохраняется в резервной копии.</p>';break
 case 6:body=check('auto','Проверять обновления при запуске стратегии',s.settings[2]==='Вкл.');break
 case 7:body=field('Профиль YouTube WS','opt',m.modes,m.modes.indexOf(s.settings[3]));break
 case 8:body=field('Канал','target',['Discord UDP','Game Filter UDP'],0)+field('Файл для замены','opt',m.files,0)+'<p>Сейчас для Discord · '+esc(m.active[0]||'не определено')+'<br>Для игр · '+esc(m.active[1]||'не определено')+'</p>';title='Заменить';break
 case 9:body='<p>Загрузить IPSet из Flowseal и включить режим loaded? Текущий список будет сохранён в .zm-backup.</p>';title='Обновить';break
 case 10:{const h=await call('hosts');if(!h.changed)return popup(cmd[n],'<p>Управляемый блок hosts актуален.</p>')
 params={digest:h.digest,entries:h.entries};body='<p>Проверьте перенаправления доменов. Записи вне блока Zapret Manager сохранятся. Копия появится рядом с hosts.</p><pre>'+esc(h.entries)+'</pre>'+details(h.preview);title='Записать в hosts';break}
 case 11:return perform(11)
 }
 popup(cmd[n],body+buttons(n,title))
}
function collect(n){
 if(n===1)params.automatic=$('automatic').checked
 const i=$('opt')?.selectedIndex
 if(n===4)params={value:choices4[i],tcp:$('tcp').value.trim(),udp:$('udp').value.trim()}
 if(n===5)params.value=choices5[i]
 if(n===6)params.value=$('auto').checked?'on':'off'
 if(n===7)params.value=more().modes[i]
 if(n===8)params={target:$('target').selectedIndex,value:more().files[i]}
}
function begin(n){
 if(n===13){
 if(s.installed)throw Error('Сначала удалите службу через отдельную кнопку над списком стратегий.')
 selected=s.strategies.filter((_,i)=>$('pick'+i).checked)
 if(!selected.length)throw Error('Отметьте хотя бы одну стратегию.')
 mode=$('testMode').selectedIndex?'dpi':'standard';params={value:mode,selected}
 confirmBox('Начать тестирование?','Выбрано стратегий: '+selected.length+'. '+(mode==='dpi'?'На время проверки IPSet переключится на any. ':'')+'Интернет может временно прерываться. Дождитесь завершения проверки.','go13','Начать')
 }else{
 params={};let ops=[]
 for(let id of ['tcp','driver','remove','cache']){params[id]=$(id).checked;if(params[id])ops.push($(id).parentElement.textContent)}
 confirmBox('Запустить диагностику?',ops.length?'Разрешённые изменения<br>'+ops.map(esc).join('<br>'):'Только проверка. Исправления и очистка не выбраны.','go12','Запустить')
 }
}
function watch(n){
 let seq=Date.now();pending=seq
 $('drag').innerHTML='<section style="width:min(720px,90vw);text-align:left"><h2>'+cmd[n]+'</h2><p id="stage">Подготовка проверки…</p><progress id="progress"></progress><pre id="live"></pre>'+(n===13?B('Остановить после текущей стратегии','cancel'):'')+'</section>'
 polling=setInterval(async()=>{try{
 let t=await call('progress');if(pending!==seq||!$('live'))return
 let m=[...t.matchAll(/\[(\d+)\/(\d+)\]\s*([^\r\n]+)/g)].pop()
 if(m){$('stage').textContent=m[1]+' из '+m[2]+' · '+m[3];$('progress').max=+m[2];$('progress').value=+m[1]-1}
 else if(t)$('stage').textContent='Идёт проверка…'
 let targets=t.match(/Targets: (\d+)/);if(targets&&m)$('stage').textContent+=' · Целей: '+targets[1];$('live').textContent=t.trim().split(/\r?\n/).slice(-7).join('\n')
 }catch{}},650)
}
async function perform(n){
 if(n===12||n===13)watch(n)
 let out='',error=''
 try{out=await call('service',JSON.stringify(params),n)||''}catch(e){error=String(e)}
 finally{pending=null;clearInterval(polling)}
 if(n===12||n===13){
 if(error&&error.includes('\n')){let a=error.split('\n');error=a.shift();out=a.join('\n')}
 if(out||!error){reports[n]={out,date:new Date().toLocaleString('ru-RU'),title:n===12?'Диагностика':params.value==='dpi'?'DPI':'HTTP и ping',ver:s.config.ver,error:error||(out.includes('[STOP]')?'Проверка остановлена':out.includes('[ERROR]')?'Выполнение прервано':'')};remember()}
 }
 if(error){render();throw Error(error)}
 if(page===2)text=await call('read','',list)
 await refresh()
 let fail=n===1&&(!s.bound||!s.running||params.value!==s.strategy)?'Установка не подтверждена':n===2&&s.installed?'Служба всё ещё зарегистрирована':''
 if(n===1&&!fail&&s.startMode!==(params.automatic?2:3))fail='Проверьте режим автозапуска в настройках';log((fail||'Результат')+' · '+cmd[n])
 if(n===12||n===13){$('report')?.scrollIntoView({behavior:'smooth'});return}
 popup(fail||cmd[n],(n<=3?'<p>'+status()+'</p>':'')+'<pre>'+esc(out)+'</pre>'+(n===11?'<p>Выбранная сборка · '+esc(s.config.ver)+'</p>'+B('Релизы GitHub','releases'):'')+buttonsClose())
}
function buttonsClose(){return '<div class="actions end">'+B('Закрыть','close','','primary')+'</div>'}


async function refresh(){s=await call('info');render()}
async function preview(path){if(!path)return;let r=await call('preview',path);archive=path;confirmBox('Zapret '+esc(r.version),'SHA-256 совпадает с официальным релизом Flowseal.<br><small style="overflow-wrap:anywhere">'+esc(r.hash)+'</small><br><br>'+(s.config.path?'Пользовательские списки и совместимые настройки будут перенесены.':'Далее выберите свою папку с правом записи и путём латиницей, например D:\\Apps. Не используйте общую сетевую папку.')+' Служба пока не изменится.','import','Импортировать')}
async function act(a){
 if(/^p\d$/.test(a)){let p=+a[1];if(p===2&&s.strategies)text=await call('read','',list);page=p;render();scrollTo(0,0);return}
 if(a.startsWith('use'))return prepare(1,s.strategies[+a.slice(3)])
 if(a==='svcOffMode'||a==='svcOnMode')return applyStartup('service_startup',a==='svcOnMode')
 if(a.startsWith('svc'))return prepare(+a.slice(3))
 if(a.startsWith('go')){let n=+a.slice(2);collect(n);return perform(n)}
 if(a.startsWith('begin'))return begin(+a.slice(5))
 if(a.startsWith('forget')){delete reports[+a.slice(6)];remember();render();return}
 if(a==='all'||a==='none'){for(let b of document.querySelectorAll('#options input'))b.checked=a==='all';count();return}
 switch(a){
 case 'toggleApp':if(s.login?.other)return confirmBox('Сменить копию менеджера?','При входе в Windows будет открываться текущая копия.','loginOn','Заменить');return applyStartup('login',!s.login?.enabled)
 case 'loginOn':return applyStartup('login',true)
 case 'toggleSvc':return confirmBox(s.startMode===2?'Отключить автозапуск службы?':'Включить автозапуск службы?',(s.startMode===2?'После перезагрузки службу потребуется запускать вручную.':'Служба будет запускаться при загрузке Windows до входа пользователя.')+' Текущее состояние службы не изменится. Windows запросит права администратора.',s.startMode===2?'svcOffMode':'svcOnMode','Применить')
 case 'close':break;case 'help':popup('Zapret Manager 0.4','<p>Импортируйте ZIP или RAR 2.0.0 релиза, затем выберите стратегию и установите службу. При обновлении или откате переустановите службу из нужной папки.</p><p>Проверки и результаты доступны в приложении. Для системных действий потребуется подтверждение Windows. Поддерживается меню Flowseal 2.0.0.</p>'+B('Релизы Flowseal','releases'));break
 case 'service':if(!s.strategies)throw Error('Сначала импортируйте ZIP или RAR 2.0.0.');menu();break
 case 'more':popup('Управление службой',[1,2,3].map(n=>row(n===1&&s.installed?'Переустановить службу':cmd[n],B('Открыть','svc'+n))).join('')+row('Статус Windows',B('Обновить','refresh')));break
 case 'refresh':await refresh();break
 case 'file':await preview(await call('pick'));break
 case 'open':case 'releases':await call(a);break
 case 'rollback':confirmBox('Откат версии','Выбранная папка сменится на предыдущую с её списками. Для смены запущенной версии потребуется переустановка службы.','back','Вернуться');break
 case 'import':case 'back':
 if(a==='import'){if(!await call('import',archive))return}else await call('rollback')
 selected=null;page=0;await refresh();log('Выбрана сборка '+s.config.ver);render()
 if(s.installed&&!s.bound&&s.strategies.includes(s.strategy))prepare(1,s.strategy)
 else if(!s.bound)confirmBox('Сборка готова','Чтобы использовать её, выберите стратегию для установки службы.','p1','Выбрать стратегию')
 break
 case 'stop':case 'start':case 'restart':await call('power',a);await refresh();if(s.running!==(a!=='stop'))throw Error('Проверьте состояние службы.');log(status());render();break
 case 'reload':text=await call('read','',list);render();break
 case 'save':text=$('edit').value;await call('write',text,list);log('Сохранён '+files[list]);toast('Сохранено');break
 case 'dedup':$('edit').value=[...new Set($('edit').value.split('\n').map(x=>x.trim()).filter(Boolean))].join('\n');break
 case 'clear':historyItems=[];localStorage.removeItem('zmEvents');render()
 }}
async function invoke(action){
 if(busy)return
 busy=true;D.close();$('drag').textContent='Выполняется операция…';$('drag').style.display='grid'
 try{await action()}catch(e){log('Ошибка операции');popup('Не удалось выполнить действие','<p style="overflow-wrap:anywhere">'+esc(e)+'</p>'+B('Закрыть','close'))}
 finally{busy=false;$('drag').style.display='none'}
}
document.onclick=e=>{if(e.target.closest('[data-a=cancel]')){e.target.textContent='Остановка запрошена';call('cancel').catch(()=>e.target.textContent='Повторить');return}let b=e.target.closest('[data-a]');if(b)invoke(()=>act(b.dataset.a));else if(e.target===D)D.close()}
function count(){if($("count"))$("count").textContent="Выбрано · "+document.querySelectorAll("#options input:checked").length+" из "+s.strategies.length}
document.onchange=e=>{count();if(e.target.dataset.k==='list'){list=e.target.selectedIndex;invoke(()=>act('reload'))}}
document.oninput=e=>{if(e.target.id==='search')for(let r of $('choices').children)r.style.display=r.textContent.toLowerCase().includes(e.target.value.toLowerCase())?'':'none'}
invoke(refresh)
window.__TAURI__.event.listen('tauri://drag-drop',e=>invoke(()=>preview(e.payload.paths[0])))
setInterval(()=>{if((!page||page===7)&&!busy&&!D.open)invokeQuiet()},5000)
async function invokeQuiet(){try{const v=await call('state');if((!page||page===7)&&!busy&&!D.open&&(s.startMode!==v.startMode||JSON.stringify(s.login)!==JSON.stringify(v.login)||s.running!==v.running||s.installed!==v.installed||s.strategy!==v.strategy))await refresh()}catch{}}


