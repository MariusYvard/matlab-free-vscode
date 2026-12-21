# Navigation dans les classes MATLAB en 0.54.0

## Parcours de navigation

Ouvrir [project054](../examples/project054) dans un dossier local de confiance. Dans [main054.m](../examples/project054/main054.m), utiliser F12 sur `Sensor054` à l’appel du constructeur puis sur `gain`. Le premier curseur cible le constructeur et le second la méthode statique publique dans [Sensor054.m](../examples/project054/+lab054/Sensor054.m). Le survol de gain propose la signature et le commentaire d’aide.

Après `lab054.Sensor054.`, le fournisseur de complétion de projet propose `gain`. Il écarte la méthode d’instance `read` et la méthode privée `hidden`. Dans le fichier de classe, la vue Plan regroupe les méthodes sous la classe. Les méthodes privées y restent visibles pour faciliter la lecture du fichier.

## Ce qui reste limité

- Cette démonstration porte sur l’éditeur. Elle ne valide pas l’exécution des classes de package ou des méthodes statiques par le moteur.
- Les fichiers doivent suivre la forme `classdef Nom` dans Nom.m, avec des blocs methods, des en-têtes sur une ligne et des fins de bloc isolées. Les attributs reconnus pour la navigation statique sont Static, Access public et Sealed. Les classes sans constructeur explicite renvoient à leur déclaration.
- Les noms de classe peuvent être qualifiés ou importés en tête de script. Pas d’inférence des types d’instances, d’héritage, de dossiers @classe, de surcharge ni de renommage F2 de méthodes. Les formats complexes ou incomplets peuvent retrouver l’ancien plan à plat. Les limites sont de 1 Mio, 50 000 lignes et 256 méthodes.

Dans extension, lancer `node --test --test-name-pattern "classes •" test/navigation.cjs`. Les contrôles utilisent une doublure de VS Code. Ils vérifient les positions CRLF, le classement des méthodes, les imports, les noms masqués et la complétion statique.

## Contrôle dans VS Code

La définition du constructeur cible la ligne 3 et celle de la méthode statique la ligne 11. Les éditions Windows x64 et portable ont réussi avec les commandes natives de VS Code. Le contrôle initial sérialisait un objet de survol en JSON et perdait son contenu. Le second lisait le texte Markdown sans décoder ses espaces insécables. Le contrôle final compare la signature et tout le commentaire en lisant la propriété value et en normalisant les entités d’espacement.

Pour le rejouer, ouvrir une copie de examples/project054 dans un profil de test. Utiliser le compagnon de [test](../extension/test/companion) comme extension de développement et le script suivant comme point d’entrée de test.

```js
const v=require('vscode'),assert=require('node:assert/strict')
exports.run=async function(){
    const {workspace,window,commands,Uri}=v
    const root=workspace.workspaceFolders[0].uri
    const doc=await workspace.openTextDocument(Uri.joinPath(root,'main054.m'))
    await window.showTextDocument(doc)
    await v.extensions.getExtension('MariusYvard.matlab-free-vscode').activate()
    const command=(name,at)=>commands.executeCommand('vscode.execute'+name+'Provider',doc.uri,doc.positionAt(at))
    for(const [symbol,line] of [['Sensor054',2],['gain',10]]){
        const index=doc.getText().indexOf(symbol)
        const found=await command('Definition',index+1)
        console.log('F12',symbol,found.map(x=>[x.uri?.path,x.range?.start?.line]))
        assert.ok(found.some(x=>x.uri.path.endsWith('/+lab054/Sensor054.m')&&x.range.start.line===line))
    }
    const items=await command('CompletionItem',doc.getText().indexOf('gain'))
    const labels=items.items.map(x=>typeof x.label==='string'?x.label:x.label.label)
    console.log('completion',labels.slice(0,8))
    assert.ok(labels.includes('gain'))
    assert.ok(!labels.includes('hidden'))
    const hovers=await command('Hover',doc.getText().indexOf('gain')+1)
    const docs=hovers.flatMap(h=>h.contents.map(c=>typeof c==='string'?c:c.value)).join('\n')
    console.log('hover',docs)
    assert.equal(docs.replaceAll('&nbsp;', ' ').trim(), '```matlab\ny = gain(x)\n```\nApply the calibration factor.')
    console.log('class navigation PASS')
}
```
