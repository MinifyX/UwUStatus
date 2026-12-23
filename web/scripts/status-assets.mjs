// Writes the status-page assets the server embeds (crates/uwustatus-server/assets/status/):
// the Suite font and its licence. Run after bumping @uwusuite/design:
//   node scripts/status-assets.mjs
// Nyu's painted poses are not embedded: the official image serves them (crates/uwustatus-server/src/nyu.rs).
import { copyFileSync, mkdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const out = join(
  dirname(fileURLToPath(import.meta.url)),
  '../../crates/uwustatus-server/assets/status',
);
const design = dirname(createRequire(import.meta.url).resolve('@uwusuite/design/package.json'));
mkdirSync(out, { recursive: true });
copyFileSync(join(design, 'fonts/UwUSans[wght].woff2'), join(out, 'uwu-sans.woff2'));
copyFileSync(join(design, 'fonts/OFL.txt'), join(out, 'OFL.txt'));
