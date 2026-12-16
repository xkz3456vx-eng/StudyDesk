import {UserRound,House,LibraryBig,NotebookPen,ListChecks,Network,Layers3,CalendarDays,ChartNoAxesCombined,Trash2,Settings2,Activity,School,Notebook,Folder,FileText,Files,CalendarCheck,ChartSpline,Atom,Pi,Globe2,Languages,FlaskConical,Landmark,Music,Palette,Leaf} from 'lucide-react'
import type {Kind} from './types'
export const views={
 home:['Accueil',House],profile:['Mon profil étudiant',UserRound],books:['Mes cahiers',LibraryBig],notes:['Notes rapides',NotebookPen],exercises:['Exercices',ListChecks],resources:['Ressources',Files],
 math:['Mathématiques',ChartSpline],studio:['Studio',Layers3],network:['Réseau',Network],planning:['Planning',CalendarDays],school:['Vie scolaire',School],progress:['Progression',ChartNoAxesCombined],
 agents:['Agents IA',Activity],trash:['Corbeille',Trash2],settings:['Paramètres',Settings2]
} as const
export type View=keyof typeof views
export const kinds:Record<Kind,readonly [string,typeof House,View]>={
 subject:['Cahier',Notebook,'books'],chapter:['Chapitre',Folder,'books'],lesson:['Leçon',FileText,'books'],note:['Note rapide',NotebookPen,'notes'],exercise:['Exercice',ListChecks,'exercises'],resource:['Ressource',Files,'resources'],exam:['Évaluation',CalendarCheck,'planning'],card:['Carte',Layers3,'studio'],graph:['Feuille de calcul',ChartSpline,'math']
}
export const pictos={Notebook,Atom,Pi,Globe2,Languages,FlaskConical,Landmark,Music,Palette,Leaf}
export const pictoNames:Record<keyof typeof pictos,string>={
 Notebook:'Cahier',Atom:'Atome',Pi:'Pi',Globe2:'Globe',Languages:'Langues',FlaskConical:'Fiole',Landmark:'Monument',Music:'Musique',Palette:'Palette',Leaf:'Feuille'
}
export const colorNames:Record<string,string>={
 '#3665d7':'Bleu','#8761cf':'Violet','#c45386':'Rose','#d46746':'Orange',
 '#c48418':'Ocre','#218861':'Vert','#158ba4':'Turquoise'
}
export const colors=Object.keys(colorNames)
