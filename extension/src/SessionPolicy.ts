// Both recovery journals must agree on every operation. A new wire ID
// must be classified before it can enter the extension or worker.
import type { Operation } from './Core'
export const mutations = ['run','chartSource','chartProject','projectSource','project','load','restoreCheckpoint','loadCsv','loadXlsx','importTraces','sequence','putMatrix','importBinary'] as const
export const standalone = [
    'action','extract','frames','analyze','diagram','chartFile','figure','simulate','models','saveSlx',
    'toolbox','component','validateMex','simulateProject','evaluateBatch','simulateBinary','projectBinary'
] as const
export const readers = ['inspect','save','saveCsv','saveXlsx','modelBindings','getMatrix'] as const
type Known = typeof mutations[number] | typeof standalone[number] | typeof readers[number]
const complete: Record<Exclude<Operation,Known>,never> = {}
void complete
export const changes: ReadonlySet<Operation> = new Set(mutations)
export const isolated: ReadonlySet<Operation> = new Set(standalone)
// Compress only identical mutations, never the number of times they execute.
// Keep the original byte budgets and a separate bound on replay work.
export type JournalItem={operation:Operation,data:string|Uint8Array,copies?:number}
export function repeated(items:JournalItem[],operation:Operation,data:string|Uint8Array){
    // Consecutive interactive sections have already resolved without any
    // dependency. Keep the checkpoint interval below 1024 executions.
    const section=operation==='chartSource'||operation==='projectSource'
    if((section?!items.length:items.length<=128||operation!=='run')||typeof data!=='string'||data.length>4096)return false
    const last=items[items.length-1]
    if(last.operation!==operation||last.data!==data||(last.copies??1)>=(section?8:64))return false
    last.copies=(last.copies??1)+1
    return true
}
export function journalAction(operation:Operation,data:string|Uint8Array){
    if(operation==='load'||operation==='restoreCheckpoint')return 'replace'
    if(data.length<=64 && (operation==='run'||operation==='projectSource'||operation==='chartSource')
        && /^\s*clear\s*;?\s*$/.test(typeof data==='string'?data:Buffer.from(data).toString()))return 'clear'
    return 'append'
}

// Interactive journal. Capture before transferring ownership to the worker,
// commit only on success. A failed compaction preserves the replay path.
const maxBytes=16*1024*1024
export class RecoveryJournal {
    readonly entries:JournalItem[]=[]
    replayable=true
    private writes=0
    private bytes=0

    clear(){
        this.entries.length=this.bytes=this.writes=0
        this.replayable=true
    }
    capture(data:string|Uint8Array){
        return typeof data==='string'?data:data.length<=maxBytes?Uint8Array.from(data):undefined
    }
    commit(operation:Operation,data:string|Uint8Array|undefined){
        if(data!==undefined){
            const action=journalAction(operation,data)
            if(action!=='append')this.clear()
            if(action==='clear'||!this.replayable)return
            this.bytes+=typeof data==='string'?2*data.length:data.length
            if(this.bytes<=maxBytes&&this.entries.length<512&&++this.writes<=8192){
                if(!repeated(this.entries,operation,data))this.entries.push({operation,data})
                return
            }
        }
        this.clear()
        this.replayable=false
    }
    due(){
        const n=this.entries.length
        return this.replayable&&n>=128&&n%128===0&&!this.entries[n-1].copies
    }
    async compact(save:()=>Promise<unknown>){
        let bytes:unknown
        try { bytes=await save() } catch { return }
        if(!(bytes instanceof Uint8Array)||bytes.length<12||bytes.length>2*1024*1024)return
        const magic=Buffer.from(bytes.buffer,bytes.byteOffset,8).toString('latin1')
        if(/^MFVS000[234]$/.test(magic))this.commit('restoreCheckpoint',bytes)
        else if(bytes.length>=128 && magic.startsWith('MATLAB 5'))this.commit('load',bytes)
    }
}
