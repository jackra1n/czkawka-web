import {
	Camera,
	ChartColumn,
	Clock,
	Copy,
	FileCode,
	FileX,
	FolderOpen,
	Images,
	Link,
	Music,
	TriangleAlert,
	Type,
	Video,
} from '@lucide/svelte';

export type ToolId =
	| 'duplicates'
	| 'empty-folders'
	| 'big-files'
	| 'empty-files'
	| 'temporary'
	| 'similar-images'
	| 'similar-videos'
	| 'same-music'
	| 'invalid-symlinks'
	| 'broken-files'
	| 'bad-extensions'
	| 'bad-names'
	| 'exif-remover';

export interface ToolDef {
	id: ToolId;
	label: string;
	icon: typeof Copy;
	// Results are groups of matching files instead of single files
	groups: boolean;
	fix?: 'rename' | 'clean';
	scanning: string;
	empty: string;
}

export const TOOLS: ToolDef[] = [
	{
		id: 'duplicates',
		label: 'Duplicate Files',
		icon: Copy,
		groups: true,
		scanning: 'Scanning for duplicates…',
		empty: 'No duplicates found.',
	},
	{
		id: 'empty-folders',
		label: 'Empty Folders',
		icon: FolderOpen,
		groups: false,
		scanning: 'Scanning for empty folders…',
		empty: 'No empty folders found.',
	},
	{
		id: 'big-files',
		label: 'Big Files',
		icon: ChartColumn,
		groups: false,
		scanning: 'Scanning for big files…',
		empty: 'No big files found.',
	},
	{
		id: 'empty-files',
		label: 'Empty Files',
		icon: FileX,
		groups: false,
		scanning: 'Scanning for empty files…',
		empty: 'No empty files found.',
	},
	{
		id: 'temporary',
		label: 'Temporary Files',
		icon: Clock,
		groups: false,
		scanning: 'Scanning for temporary files…',
		empty: 'No temporary files found.',
	},
	{
		id: 'similar-images',
		label: 'Similar Images',
		icon: Images,
		groups: true,
		scanning: 'Scanning for similar images…',
		empty: 'No similar images found.',
	},
	{
		id: 'similar-videos',
		label: 'Similar Videos',
		icon: Video,
		groups: true,
		scanning: 'Scanning for similar videos…',
		empty: 'No similar videos found.',
	},
	{
		id: 'same-music',
		label: 'Music Duplicates',
		icon: Music,
		groups: true,
		scanning: 'Scanning for same music…',
		empty: 'No same music found.',
	},
	{
		id: 'invalid-symlinks',
		label: 'Invalid Symlinks',
		icon: Link,
		groups: false,
		scanning: 'Scanning for invalid symlinks…',
		empty: 'No invalid symlinks found.',
	},
	{
		id: 'broken-files',
		label: 'Broken Files',
		icon: TriangleAlert,
		groups: false,
		scanning: 'Scanning for broken files…',
		empty: 'No broken files found.',
	},
	{
		id: 'bad-extensions',
		label: 'Bad Extensions',
		icon: FileCode,
		groups: false,
		fix: 'rename',
		scanning: 'Scanning for bad extensions…',
		empty: 'No bad extensions found.',
	},
	{
		id: 'bad-names',
		label: 'Bad Names',
		icon: Type,
		groups: false,
		fix: 'rename',
		scanning: 'Scanning for bad names…',
		empty: 'No bad names found.',
	},
	{
		id: 'exif-remover',
		label: 'Exif Remover',
		icon: Camera,
		groups: false,
		fix: 'clean',
		scanning: 'Scanning for EXIF data…',
		empty: 'No files with EXIF found.',
	},
];

export const TOOL = Object.fromEntries(TOOLS.map((t) => [t.id, t])) as Record<ToolId, ToolDef>;

export function isToolId(id: unknown): id is ToolId {
	return typeof id === 'string' && id in TOOL;
}
