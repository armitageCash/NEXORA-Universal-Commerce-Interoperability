// Copia /schemas a dist/ para publicarlos como paquete.
import { cpSync, rmSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { join, dirname } from 'node:path'
const here = dirname(fileURLToPath(import.meta.url))
const out = join(here, '..', 'dist')
rmSync(out, { recursive: true, force: true })
cpSync(join(here, '..', '..', '..', 'schemas'), out, { recursive: true })
console.log('schemas copiados a', out)
