import {exampleNames,extraSignatures,referenceFor} from './ReferenceExamples'
import {classOutline,registerNavigation} from './Navigation'
import {toolboxNames} from './Addons'
import * as vscode from 'vscode'
import { RustSession } from './RustSession'
import { formatMatlab } from './MatlabFormat'

const signatures: Record<string,string> = {
    ...extraSignatures,
    sort:'[B,I] = sort(A,dim,direction)',sortrows:'[B,I] = sortrows(A,columns)',
    contains:'contains(str,pattern)',startsWith:'startsWith(str,pattern)',endsWith:'endsWith(str,pattern)',
    strjoin:"result = strjoin(parts,delimiter)",join:"result = join(parts,delimiter)",
    split:"parts = split(text,delimiter)",str2double:"numbers = str2double(text)",sprintf:"text = sprintf(format,...)",
    strcat:'result = strcat(a,b,...)',strsplit:'[fields,matches] = strsplit(text,delimiter)',
    strcmpi:'strcmpi(a,b)',strcmp:'strcmp(a,b)',strtrim:'strtrim(str)',strlength:'strlength(str)',
    lower:'lower(str)',upper:'upper(str)',replace:'replace(str,old,new)',strrep:'strrep(str,old,new)',strfind:'strfind(str,pattern)',
    exist:"exist(name,'var')",narginchk:'narginchk(min,max)',nargoutchk:'nargoutchk(min,max)',
    clearvars:'clearvars -except name',clc:'clc',close:'close all',
    linsolve:'linsolve(A,B,opts)',lsqminnorm:'lsqminnorm(A,B,tol)',
    tril:'tril(A,k)',triu:'triu(A,k)',istril:'istril(A)',istriu:'istriu(A)',
    gradient:'[Fx,Fy,Fz] = gradient(F,h)',polyder:'p = polyder(a)',polyint:'p = polyint(a,k)',
    normalize:'[N,C,S] = normalize(A,dim,method)',vecnorm:'vecnorm(A,p,dim)',assert:'assert(condition,message)',
    freqz:'[h,f] = freqz(b,a,n,fs)',impz:'[h,t] = impz(b,a,n,fs)',blackman:"blackman(n,'periodic')",bartlett:'bartlett(n)',
    cart2pol:'[theta,rho,z] = cart2pol(x,y,z)',pol2cart:'[x,y,z] = pol2cart(theta,rho,z)',
    cart2sph:'[az,el,r] = cart2sph(x,y,z)',sph2cart:'[x,y,z] = sph2cart(az,el,r)',
    deg2rad:'deg2rad(d)',rad2deg:'rad2deg(r)',sind:'sind(d)',cosd:'cosd(d)',tand:'tand(d)',
    asin:'asin(x)',acos:'acos(x)',atan:'atan(x)',asind:'asind(x)',acosd:'acosd(x)',atand:'atand(x)',
    atan2:'atan2(y,x)',atan2d:'atan2d(y,x)',hypot:'hypot(x,y)',
    sinc:'sinc(x)',nextpow2:'nextpow2(x)',mag2db:'mag2db(x)',db2mag:'db2mag(x)',pow2db:'pow2db(x)',db2pow:'db2pow(x)',median:'median(x)',var:'var(x)',
    conv2:"conv2(A,B,'same')",hilbert:"hilbert(x,n)",conv:"conv(a,b,'same')",xcorr:'xcorr(x,y)',interp1:'interp1(x,v,xq,method,extrapolation)',ifft2:"ifft2(Y,m,n,'symmetric')",ifftn:"ifftn(Y,sz,'symmetric')",polyval:'polyval(p,x)',
    trapz:'trapz(x,y)',cumtrapz:'cumtrapz(x,y)',movmin:'movmin(x,k,dim)',movmax:'movmax(x,k,dim)',movmean:'movmean(x,k,dim)',movsum:'movsum(x,k,dim)',diff:'diff(x,n,dim)',
    cummin:'cummin(A,dim,direction,nanflag)',cummax:'cummax(A,dim,direction,nanflag)',
    cumsum:'cumsum(A,dim,direction,nanflag)',cumprod:'cumprod(A,dim,direction,nanflag)',
    sum:'sum(A,vecdim,missingflag)',mean:'mean(A,vecdim,missingflag)',prod:'prod(A,vecdim,missingflag)',
    any:'any(A,vecdim)',all:'all(A,vecdim)',
    pwelch:'[P,f] = pwelch(x,window,noverlap,nfft,fs)',periodogram:'[P,f] = periodogram(x,[],nfft,fs)',
    spectrogram:'[S,f,t,P] = spectrogram(x,window,noverlap,nfft,fs)',
    tukeywin:'tukeywin(n,0.5)',gausswin:'gausswin(n,2.5)',blackmanharris:"blackmanharris(n,'periodic')",
    quiver:'quiver(X,Y,U,V)',ode15i:'[t,y] = ode15i(F,tspan,y0,yp0)',
    rms:'rms(x)',hann:"hann(n,'periodic')",hamming:'hamming(n)',rectwin:'rectwin(n)',
    ss:'ss(A,B,C,D,Ts)',ssdata:'[A,B,C,D,Ts] = ssdata(sys)',pid:'pid(Kp,Ki,Kd,Tf,Ts)',
    series:'series(sys1,sys2)',c2d:"c2d(sys,Ts,'zoh')",freqresp:'freqresp(sys,w)',logspace:'logspace(a,b,n)',
    bode:'[mag,phase,w] = bode(sys,w)',nyquist:'[re,im,w] = nyquist(sys,w)',
    tf:'tf(num,den,Ts)',feedback:'feedback(G,H,sign)',dcgain:'dcgain(sys)',filter:'filter(b,a,x)',
    step:'[y,t] = step(sys,t)',impulse:'[y,t] = impulse(sys,t)',lsim:'[y,t] = lsim(sys,u,t)',
    eig:'[V,D] = eig(A)',svd:"[U,s,V] = svd(A,'econ','vector')",cond:'cond(A,2)',rank:'rank(A,tol)',pinv:'pinv(A,tol)',det:'det(A)',
    ode23tb:'[t,y] = ode23tb(fun,tspan,y0)',ode45:'[t,y] = ode45(fun,tspan,y0)',integral:'integral(fun,a,b)',fzero:'fzero(fun,[a b])',
    subplot:'subplot(rows,cols,index)',scatter:'scatter(x,y)',surf:'surf(X,Y,Z)',mesh:'mesh(X,Y,Z)',
    meshgrid:'[X,Y] = meshgrid(x,y)',plot:'plot(x,y)',reshape:'reshape(A,m,n,...)',
    fliplr:'fliplr(A)',flipud:'flipud(A)',flip:'flip(A,dim)',circshift:'circshift(A,K,dim)',
    permute:'permute(A,dimorder)',ipermute:'ipermute(A,dimorder)',
    lsqnonlin:'[x,resnorm,residual,exitflag,output] = lsqnonlin(fun,x0,lb,ub)',
    fsolve:'[x,fval,exitflag,output] = fsolve(fun,x0)',
    pcg:'[x,flag,relres,iter,resvec] = pcg(A,b,tol,maxit,M)',mldivide:'mldivide(A,B)',mrdivide:'mrdivide(B,A)',
    rgb2gray:"gray = rgb2gray(rgb)",
    mat2gray:"I = mat2gray(A,[min max])",
    imcomplement:"J = imcomplement(I)",
    graythresh:"level = graythresh(I)",
    imbinarize:"BW = imbinarize(I,level)",
    imfilter:"J = imfilter(I,h,'replicate','corr','same')",
    filter2:"Y = filter2(H,X,'same')", xcorr2:'C = xcorr2(A,B)', rot90:'B = rot90(A,k)',
    cross:'C = cross(A,B,dim)',
    imgaussfilt:"J = imgaussfilt(I,sigma)",
    medfilt2:"J = medfilt2(I,[3 3],'symmetric')",
    imresize:"J = imresize(I,[rows cols],'bilinear')",
    fir1:"b = fir1(n,Wn,'low' | 'high' | 'bandpass' | 'stop')",
    filtfilt:"y = filtfilt(b,a,x)",
    butter:"[b,a] = butter(n,[f1 f2],'bandpass')",
    sparse:'sparse(i,j,v,m,n)',speye:'speye(m,n)',full:'full(S)',issparse:'issparse(A)',
    kaiser:'w = kaiser(n,beta)',nuttallwin:'w = nuttallwin(n)',flattopwin:'w = flattopwin(n)',
    barthannwin:'w = barthannwin(n)',bohmanwin:'w = bohmanwin(n)',parzenwin:'w = parzenwin(n)',triang:'w = triang(n)',
    dct:"y = dct(x,n,dim,'Type',2)",idct:"x = idct(y,n,dim,'Type',2)",
    dct2:'Y = dct2(X)',idct2:'X = idct2(Y)',dctmtx:'D = dctmtx(n)',dftmtx:'F = dftmtx(n)',
    interpft:'y = interpft(x,n,dim)',
    fft:'fft(A,n,dim)',ifft:'ifft(A,n,dim)',find:'[i,j,v] = find(A)',arrayfun:'arrayfun(fun,A)',
    cellfun:'cellfun(fun,C)',struct:"struct('field',value)",linspace:'linspace(a,b,n)'
}
export const functions = new Set([...exampleNames,...Object.keys(signatures), ...(
    'plot3 scatter3 histogram bar stairs stem errorbar classdef properties methods class isa isobject area imagesc heatmap contour title xlabel ylabel zlabel size length numel ndims squeeze cat zeros ones eye diag inv norm abs angle real imag complex conj sin cos tan sqrt exp log log10 '+
    'std min max fft2 ifft2 fftn ifftn fftshift ifftshift nnz isfinite isnan isinf logical islogical isreal isnumeric '+
    'isempty iscell isfield isstruct fieldnames cell cell2mat feval disp transpose round ceil floor'
).split(' ')])

export function registerLanguageTools(context:vscode.ExtensionContext) {
    function format(doc:vscode.TextDocument, options:vscode.FormattingOptions,
        token:vscode.CancellationToken, range?:vscode.Range) {
        if(token.isCancellationRequested)return []
        const first=range?.start.line??0
        let last=range?.end.line??(doc.lineCount-1)
        if(range&&last>first&&range.end.character===0)last--
        const lines=doc.getText().split(/\r\n|\n|\r/)
        return formatMatlab(lines,options,first,last,()=>token.isCancellationRequested)
            .map(({line,text})=>vscode.TextEdit.replace(doc.lineAt(line).range,text))
    }
    context.subscriptions.push(
        vscode.languages.registerDocumentFormattingEditProvider('matlab',{
            provideDocumentFormattingEdits:format
        }),
        vscode.languages.registerDocumentRangeFormattingEditProvider('matlab',{
            provideDocumentRangeFormattingEdits:(doc,range,options,token)=>format(doc,options,token,range)
        })
    )
    registerNavigation(context,signatures,functions)
    const engine = new RustSession()
    const issues = vscode.languages.createDiagnosticCollection('matlab-free')
    const timers = new Map<string,NodeJS.Timeout>()
    const symbols = new Map<string,string[]>()
    function clear(doc:vscode.TextDocument) {
        const key=doc.uri.toString()
        clearTimeout(timers.get(key))
        timers.delete(key)
        symbols.delete(key)
        issues.delete(doc.uri)
    }
    function schedule(doc:vscode.TextDocument) {
        if (doc.languageId!=='matlab') return
        const key=doc.uri.toString()
        clearTimeout(timers.get(key))
        timers.set(key,setTimeout(async ()=>{
            timers.delete(key)
            const version=doc.version, text=doc.getText()
            if (text.length>1024*1024) return clear(doc)
            try {
                const result=await engine.call('analyze',text)
                if (doc.isClosed || version!==doc.version) return
                symbols.set(key,result.symbols)
                issues.set(doc.uri,result.errors.map(({line,message}:{line:number,message:string})=>{
                    const range=doc.lineAt(Math.min(doc.lineCount-1,Math.max(0,line-1))).range
                    const diag=new vscode.Diagnostic(range,message,vscode.DiagnosticSeverity.Warning)
                    diag.source='MATLAB Free'
                    return diag
                }))
            } catch {
                if (!doc.isClosed && version===doc.version) clear(doc)
            }
        },180))
    }
    const K=vscode.CompletionItemKind
    context.subscriptions.push(engine,issues,
        vscode.workspace.onDidOpenTextDocument(schedule),
        vscode.workspace.onDidChangeTextDocument(e=>schedule(e.document)),
        vscode.workspace.onDidCloseTextDocument(clear),
        {dispose(){for(const timer of timers.values()) clearTimeout(timer)}},
        vscode.languages.registerCompletionItemProvider('matlab',{
            provideCompletionItems(doc) {
                const vars=(symbols.get(doc.uri.toString())??[]).map(name=>new vscode.CompletionItem(name,K.Variable))
                return vars.concat([...new Set([...functions,...toolboxNames()])].map(name=>{
                    const item=new vscode.CompletionItem(name,K.Function)
                    item.detail=signatures[name]??'MATLAB Free · Rust'
                    return item
                }))
            }
        }),
        vscode.languages.registerDocumentSymbolProvider('matlab',{
            provideDocumentSymbols(doc){
                const cls=doc.lineCount<50000?classOutline(doc.getText()):undefined
                if(cls&&!cls.hasHelpers){
                    const symbol=(name:string,kind:vscode.SymbolKind,line:number,last:number)=>{
                        const title=doc.lineAt(line).range
                        return new vscode.DocumentSymbol(name,'',kind,new vscode.Range(title.start,doc.lineAt(last).range.end),title)
                    }
                    const parent=symbol(cls.name,vscode.SymbolKind.Class,cls.line,cls.last)
                    parent.children=cls.methods.map(m=>symbol(m.name,m.name===cls.name?
                        vscode.SymbolKind.Constructor:vscode.SymbolKind.Method,m.line,m.last))
                    return [parent]
                }
                const headings:{line:number,name:string,kind:vscode.SymbolKind}[]=[]
                let comment=false
                for(let line=0;line<doc.lineCount;line++){
                    const text=doc.lineAt(line).text.trim()
                    if(text==='%{'){comment=true;continue}
                    if(text==='%}'){comment=false;continue}
                    if(comment)continue
                    const fn=/^function\s+(?:(?:\[[^\]]*\]|\w+)\s*=\s*)?([a-zA-Z]\w*(?:\.\w+)*)/.exec(text)
                    const cls=/^classdef\s+(?:\([^)]*\)\s*)?([a-zA-Z]\w*)/.exec(text)
                    if(fn||cls)headings.push({line,name:(fn||cls)![1],kind:fn?vscode.SymbolKind.Function:vscode.SymbolKind.Class})
                    else if(text.startsWith('%%'))headings.push({line,name:text.slice(2).trim()||'Section '+(line+1),kind:vscode.SymbolKind.Module})
                }
                return headings.map(({line,name,kind},i)=>{
                    const title=doc.lineAt(line).range
                    const end=doc.lineAt((headings[i+1]?.line??doc.lineCount)-1).range.end
                    return new vscode.DocumentSymbol(name,'',kind,new vscode.Range(title.start,end),title)
                })
            }
        }),
        vscode.languages.registerHoverProvider('matlab',{
            provideHover(doc,pos) {
                const range=doc.getWordRangeAtPosition(pos)
                if (!range) return
                const name=doc.getText(range)
                const ref=referenceFor(name)
                const signature=Object.prototype.hasOwnProperty.call(signatures,name)?signatures[name]:undefined
                if(ref){
                    const fr=vscode.env.language.toLowerCase().startsWith('fr')
                    const md=new vscode.MarkdownString()
                    md.appendCodeblock(signature??ref.example,'matlab')
                    if(signature&&signature!==ref.example)md.appendCodeblock(ref.example,'matlab')
                    md.appendMarkdown(fr?'Forme couverte par un test ciblé. ':'Covered by a focused test. ')
                    md.appendMarkdown('[MathWorks ↗]('+ref.url+')')
                    return new vscode.Hover(md,range)
                }
                if(signature)return new vscode.Hover({language:'matlab',value:signature},range)
            }
        }))
    vscode.workspace.textDocuments.forEach(schedule)
}
