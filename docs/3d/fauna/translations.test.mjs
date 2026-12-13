import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {catalog} from './catalog.js'
import {english} from './english.js'

test('each field guide matches its interactive species profiles', () => {
  const read = file => readFileSync(new URL('../../'+file, import.meta.url),'utf8')
  const en = read('bestiary.md'), pt = read('bestiario.md')
  assert.equal(Object.keys(english).length,catalog.length)
  for (const item of catalog) {
    const [rule, description] = english[item.slug]
    for (const [guide, title, body] of [[en,rule,description],[pt,item.rule,item.description]]) {
      const section = guide.split('### '+item.number+' · ')[1].split('\n##')[0]
      assert(section.includes(item.name) && section.includes(title) && section.includes(body), item.slug)
    }
  }
})
