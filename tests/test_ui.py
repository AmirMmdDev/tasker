"""Run: python -m pip install playwright; python -m playwright install chromium; python tests/test_ui.py.
Uses a mock native IPC transport; does not certify Windows WebView or Rust storage.
"""
from pathlib import Path
from playwright.sync_api import sync_playwright
import json, os, sys
root=Path(__file__).resolve().parents[1]
html=(root/'Tasker-preview.html').read_text(encoding='utf-8')
passed=[]
def check(name,expr):
    assert expr,name
    passed.append(name); print('PASS',name,flush=True)
with sync_playwright() as p:
    chromium=os.environ.get('CHROMIUM_PATH')
    if not chromium and Path('/usr/bin/chromium').exists():chromium='/usr/bin/chromium'
    b=p.chromium.launch(headless=True,**({'executable_path':chromium} if chromium else {}),args=['--no-sandbox'])
    page=b.new_page(viewport={'width':1366,'height':860});errors=[];page.on('pageerror',lambda e: errors.append(str(e)))
    page.evaluate('window.ipc={postMessage:s=>{window.lastMessage=JSON.parse(s);}}');page.set_content(html)
    def nav(v):page.locator(f'#sidebar [data-act=nav][data-value="{v}"]').click()
    def click(a,v=None):page.locator(f'[data-act="{a}"]'+(f'[data-value="{v}"]' if v is not None else '')).first.click()
    def save():page.locator('#dialogForm button[type=submit]').click()
    check('startup',page.locator('h1').inner_text()=='Overview')
    page.locator('#quickForm input').fill('Review physics');page.locator('#quickForm button').click();check('quick task and IPC save',page.evaluate('P.tasks.length===1 && lastMessage.type==="save"'))
    tid=page.evaluate('P.tasks[0].id');nav('today');page.locator(f'[data-done="{tid}"]').first.check();check('task completion',page.evaluate('P.tasks[0].done && P.tasks[0].doneAt===day()'))
    click('undo');check('undo',page.evaluate('!P.tasks[0].done'));click('redo');check('redo',page.evaluate('P.tasks[0].done'))
    page.evaluate('''P.tasks.push(normalizeTask({id:'old',title:'Old completed',date:day(-4),done:true}),normalizeTask({id:'future',title:'Far task',notes:'unique future notes',date:day(40)}),normalizeTask({id:'repeat',title:'Recurring',event:true,date:day(-7),time:'23:55',repeat:'weekly'}));render()''')
    check('old completion excluded from today',page.locator('#content').get_by_text('Old completed').count()==0)
    page.locator('#search').fill('unique future notes');page.wait_for_timeout(200);check('global search includes notes and future',page.locator('#content').get_by_text('Far task').count()==1);page.locator('#search').fill('');page.wait_for_timeout(150)
    check('recurring event in upcoming',page.locator('#inspector').get_by_text('Recurring').count()>0)
    nav('calendar');check('late events remain in calendar bounds',page.evaluate('''(()=>{let e=document.querySelector('[data-task="repeat"].calevent');return e && e.offsetTop+e.offsetHeight<=1152})()'''))
    for mode in ['day','3days','month','year','agenda','week']:
        click('calendar-mode',mode);check('calendar '+mode,page.locator('#content').inner_text()!='')
    nav('focus')
    for style in ['classic','ring','flip']:
        page.locator(f'#content [data-act=clock][data-value="{style}"]').click();check('clock '+style,page.locator(f'#content [data-clock={style}]').count()==1)
    page.locator('#content [data-act=timer-toggle]').click();page.wait_for_timeout(1100);check('timer countdown',page.evaluate('timerState().run && remaining(timerState())<1500'))
    before=page.evaluate('timerState().deadline');page.locator('#content [data-act=clock][data-value=ring]').click();check('style change preserves session',page.evaluate('timerState().deadline')==before)
    page.locator('#content [data-act=timer-toggle]').click();left=page.evaluate('timerState().remaining');check('pause preserves time',0<left<1500)
    page.locator('#content [data-act=timer-reset]').click();check('reset timer',page.evaluate('remaining(timerState())===1500'))
    page.evaluate('timerState().remaining=1;timerState().duration=60;timerToggle()');page.wait_for_timeout(1600);check('focus completion logs and enters break',page.evaluate('P.sessions.length===1 && timerState().phase==="break" && !timerState().run'))
    page.evaluate('timerState().phase="focus";timerReset();timerToggle();db.profiles.push(profile("Other"));switchProfile(1)');check('profile change pauses old timer',page.evaluate('!db.profiles[0].timer.run && !timerState().run && P.name==="Other"'));page.evaluate('switchProfile(0)')
    nav('projects');click('new-project');page.locator('[name=name]').fill('Project A');save();check('create project',page.evaluate('P.projects.length===1'))
    nav('habits');click('new-habit');page.locator('[name=name]').fill('Read');page.locator('[name=target]').fill('3');save();check('create numeric habit',page.evaluate('P.habits[0].target===3'));page.locator('[data-act=habit-count]').last.click();check('increment habit',page.evaluate('P.habits[0].counts[day()]===1'))
    nav('study');click('new-course');page.locator('[name=name]').fill('Physics');save();check('create course',page.evaluate('P.courses.length===1'));click('log-study');page.locator('[name=min]').fill('45');save();check('study log',page.evaluate('P.study.length===1'))
    course=page.evaluate('P.courses[0].id');page.evaluate(f'P.tasks.push(normalizeTask({{title:"Course homework",tag:"{course}",date:day()}}));render()');click('edit-course',course);page.locator('[data-modal-delete]').click();check('course deletion preserves study and tasks',page.evaluate('P.study.length===1 && P.tasks.some(t=>t.title==="Course homework" && t.tag==="inbox")'));nav('trash');click('recover');check('restore course and link',page.evaluate('P.courses.length===1 && P.tasks.some(t=>t.title==="Course homework" && t.tag===P.courses[0].id)'))
    nav('all');page.evaluate(f'selected="{tid}";render()');click('trash-task',tid);check('soft delete',page.evaluate(f'!P.tasks.some(t=>t.id==="{tid}") && P.trash.some(x=>x.item.id==="{tid}")'));nav('trash');click('recover');check('restore task',page.evaluate(f'P.tasks.some(t=>t.id==="{tid}")'))
    nav('analytics');check('analytics',page.locator('#content .metric').count()>=5)
    click('settings');page.locator('[name=lang]').select_option('fa');page.locator('[name=cal]').select_option('j');page.locator('[name=theme]').select_option('purple');page.locator('[name=clock]').select_option('flip');save();page.wait_for_timeout(120);check('settings language theme clock',page.evaluate('document.documentElement.dir==="rtl" && db.settings.theme==="purple" && db.settings.clock==="flip" && db.cal==="j"'))
    nav('focus');page.set_viewport_size({'width':820,'height':560});check('small viewport no horizontal page overflow',page.evaluate('document.documentElement.scrollWidth<=innerWidth && document.querySelector(".top").scrollWidth<=document.querySelector(".top").clientWidth+2'))
    check('no UI exceptions',not errors)
    # Simulate legacy payload and restart with a saved active timer.
    legacy={'cur':0,'focus':30,'cal':'j','profiles':[{'name':'Legacy','tasks':[{'id':123,'title':'old task','date':'2026-12-27','tag':'#work','subtasks':['test']}],'lists':[{'id':'#work','name':'Work','color':'#ffb300'}],'courses':[],'study':[],'habits':[]}]}
    q=b.new_page();q.on('pageerror',lambda e:errors.append(str(e)));q.evaluate('''s=>{window.__SAVED__=encodeURIComponent(s);window.ipc={postMessage:()=>{}}}''',json.dumps(legacy));q.set_content(html);check('legacy JSON migration',q.evaluate('db.schemaVersion===2 && P.name==="Legacy" && P.tasks[0].id==="123" && P.tasks[0].subtasks[0].title==="test" && db.settings.focus===30'))
    saved=q.evaluate('timerToggle();JSON.stringify(db)');r=b.new_page();r.evaluate('''s=>{window.__SAVED__=encodeURIComponent(s);window.ipc={postMessage:()=>{}}}''',saved);r.set_content(html);check('timer restore on reload',r.evaluate('timerState().run && timerState().deadline> Date.now()'))
    bad=b.new_page();bad.evaluate('window.__SAVED__=encodeURIComponent("{broken");window.ipc={postMessage:()=>{}}');bad.set_content(html);check('damaged JSON read-only',bad.evaluate('locked===true'))
    b.close()
print(f'{len(passed)} UI checks passed')
