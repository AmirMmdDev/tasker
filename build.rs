use std::{env,fs,path::PathBuf};
fn main(){
    let files=["model.js","dates.js","i18n.js","timer.js","views.js","dialogs.js","app.js"];
    for name in ["index.html","styles.css"].iter().chain(files.iter()){println!("cargo:rerun-if-changed=ui/{name}");}
    let mut js=String::new();for name in files{js.push_str(&fs::read_to_string(format!("ui/{name}")).expect("UI module").replace("</script","<\\/script"));js.push('\n');}
    let template=fs::read_to_string("ui/index.html").expect("UI template");let css=fs::read_to_string("ui/styles.css").expect("UI CSS");let html=template.replace("/*__CSS__*/",&css).replace("/*__JS__*/",&js);
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("tasker.html"),html).expect("write embedded UI");
}
