from pathlib import Path
root=Path(__file__).resolve().parent
parts=['model.js','dates.js','i18n.js','timer.js','views.js','dialogs.js','app.js']
html=(root/'index.html').read_text(encoding='utf-8').replace('/*__CSS__*/',(root/'styles.css').read_text(encoding='utf-8')).replace('/*__JS__*/','\n'.join((root/p).read_text(encoding='utf-8').replace('</script','<\\/script') for p in parts))
(root.parent/'Tasker-preview.html').write_text(html,encoding='utf-8')
