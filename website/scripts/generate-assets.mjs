import sharp from 'sharp';
import { readFile, writeFile } from 'node:fs/promises';

const root = new URL('../public/', import.meta.url);
const source = await readFile(new URL('og.svg', root));
await writeFile(new URL('og.png', root), await sharp(source).png().toBuffer());
console.log('Generated the original 1200 × 630 social image.');
