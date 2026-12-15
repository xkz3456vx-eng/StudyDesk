export type Kind = 'subject'|'chapter'|'lesson'|'note'|'exercise'|'resource'|'exam'|'card'|'graph'
export interface Item {
 id:string
 kind:Kind
 parentId:string|null
 title:string
 content:string
 color:string
 icon:string
 year:string
 due:string
 done:boolean
 meta:Record<string,any>
 version:number
 updatedAt:string
 createdAt:string
 deleted:boolean
}
declare global {
 interface Window {
  desk:{
   call:(op:string,args?:any)=>Promise<any>
   beforeClose:(callback:()=>Promise<boolean>)=>()=>void
  }
 }
}
