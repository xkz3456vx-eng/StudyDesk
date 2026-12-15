import {invoke} from '@tauri-apps/api/core'
import {getCurrentWindow} from '@tauri-apps/api/window'
if(!window.desk)window.desk={
 call:(op,args={})=>invoke('desk',{op,args}),
 beforeClose(fn){
 const w=getCurrentWindow()
 const listener=w.onCloseRequested(async e=>{e.preventDefault();if(await fn()) await w.destroy()})
 return ()=>{listener.then(stop=>stop())}
 }
}
