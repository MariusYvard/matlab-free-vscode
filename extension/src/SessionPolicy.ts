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
export function journalAction(operation:Operation,data:string|Uint8Array){
    if(operation==='load'||operation==='restoreCheckpoint')return 'replace'
    if(data.length<=64 && (operation==='run'||operation==='projectSource'||operation==='chartSource')
        && /^\s*clear\s*;?\s*$/.test(typeof data==='string'?data:Buffer.from(data).toString()))return 'clear'
    return 'append'
}
