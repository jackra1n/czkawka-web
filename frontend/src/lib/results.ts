import type { ScanResults, ScannedFile } from '#lib/api.ts';
import type { ToolId } from '#lib/tools.ts';

export type ColDef = { key: string; label: string; width: number; minWidth: number };

export const COLUMNS: Record<ToolId, ColDef[]> = {
	duplicates: [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 240, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 360, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'empty-files': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'filename', label: 'Filename', width: 300, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 400, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'empty-folders': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'filename', label: 'Folder', width: 300, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 400, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'big-files': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 240, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 360, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	temporary: [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 240, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 360, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'similar-images': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'dimensions', label: 'Dimensions', width: 100, minWidth: 50 },
		{ key: 'similarity', label: 'Similarity', width: 100, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 200, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 300, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'similar-videos': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'dimensions', label: 'Dimensions', width: 100, minWidth: 50 },
		{ key: 'similarity', label: 'Duration', width: 100, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 200, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 300, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'same-music': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'similarity', label: 'Track', width: 180, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 200, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 300, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'invalid-symlinks': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'similarity', label: 'Destination', width: 240, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 200, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 300, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'broken-files': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'similarity', label: 'Error', width: 240, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 200, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 300, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'bad-extensions': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'similarity', label: 'Extension', width: 200, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 200, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 300, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'exif-remover': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 220, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 280, minWidth: 50 },
		{ key: 'exif-tags', label: 'EXIF Tags', width: 260, minWidth: 80 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
	'bad-names': [
		{ key: 'checkbox', label: '', width: 40, minWidth: 20 },
		{ key: 'size', label: 'Size', width: 110, minWidth: 50 },
		{ key: 'similarity', label: 'New Name', width: 220, minWidth: 50 },
		{ key: 'filename', label: 'Filename', width: 200, minWidth: 50 },
		{ key: 'path', label: 'Path', width: 300, minWidth: 50 },
		{ key: 'modified', label: 'Modified', width: 150, minWidth: 50 },
	],
};

export function splitPath(fullPath: string): { name: string; dir: string } {
	const lastSep = Math.max(fullPath.lastIndexOf('/'), fullPath.lastIndexOf('\\'));
	if (lastSep === -1) return { name: fullPath, dir: '' };
	return { name: fullPath.slice(lastSep + 1), dir: fullPath.slice(0, lastSep) };
}

export function pixelCount(dimensions?: string): number {
	const match = dimensions?.match(/^(\d+)x(\d+)$/);
	return match ? Number(match[1]) * Number(match[2]) : 0;
}

function sortValue(file: ScannedFile, groupSize: number, key: string): string | number {
	switch (key) {
		case 'size':
			return file.size ?? groupSize;
		case 'filename':
			return splitPath(file.path).name.toLowerCase();
		case 'path':
			return splitPath(file.path).dir.toLowerCase();
		case 'modified':
			return file.modified_date ?? 0;
		case 'dimensions':
			return pixelCount(file.dimensions);
		case 'similarity':
			return file.similarity ?? '';
		case 'exif-tags':
			return file.exif_tags?.length ?? 0;
		default:
			return '';
	}
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });

function toNumber(value: string | number): number {
	if (typeof value === 'number') return value;
	return value.trim() === '' ? NaN : Number(value.replace(/%$/, ''));
}

function compareValues(a: string | number, b: string | number): number {
	if (a === b) return 0;
	const aNum = toNumber(a);
	const bNum = toNumber(b);
	if (!isNaN(aNum) && !isNaN(bNum)) return aNum - bNum;
	return collator.compare(String(a), String(b));
}

// Files are sorted inside their group, groups are sorted by their first file
export function sortResults(results: ScanResults, key: string, desc: boolean): ScanResults {
	const dir = desc ? -1 : 1;
	const groups = results.groups.map((group) => {
		const keyed = group.files.map((file) => ({ file, value: sortValue(file, group.size, key) }));
		keyed.sort((a, b) => dir * compareValues(a.value, b.value));
		return { group: { ...group, files: keyed.map((k) => k.file) }, value: keyed[0].value };
	});
	groups.sort((a, b) => dir * compareValues(a.value, b.value));
	return { ...results, groups: groups.map((g) => g.group) };
}
