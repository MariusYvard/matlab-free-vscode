/**
 * MsgParser.ts — matlab-free-vscode
 *
 * Sépare le flux entrant du moteur d'exécution Octave (TCP + stdout) en :
 *   1. Notifications visuelles MFV  → événement 'mfv', dispatch panneaux
 *   2. Texte brut (disp, fprintf...) → événement 'text', output channel
 *
 * Protocole : les notifications sont encadrées par __MFV__...__MFV__
 * (émises par __mfv_notify__.m).
 *
 * Note : ce parser n'est plus utilisé pour le LSP. Le process LSP a son
 * propre pipe stdin/stdout direct vers le LanguageClient.
 */

import { EventEmitter } from 'events'
import { StringDecoder } from 'string_decoder'
import { Core } from './Core'

// Only the pending text and decoder belong to each socket.
let shared: Core | undefined

export type MfvMessageType =
    | 'figure' | 'patch' | 'surf'
    | 'colormap' | 'colorbar'
    | 'camlight' | 'lighting'
    | 'axis' | 'drawnow' | 'title'
    | 'vrml' | '3d'
    | 'workspace' | 'error'

export interface MfvMessage {
    type: MfvMessageType
    [key: string]: any
}

export class MsgParser extends EventEmitter {
    private buffer = ''
    private decoder = new StringDecoder('utf8')

    feed(chunk: Buffer | string): void {
        const input = this.buffer + (typeof chunk === 'string' ? chunk : this.decoder.write(chunk))
        const { tail, messages, text } = (shared ??= new Core()).call('frames', input)
        this.buffer = tail.length <= 8 * 1024 * 1024 ? tail : ''
        for (const msg of messages) this.emit('mfv', msg)
        if (text) this.emit('text', text)
    }
}
