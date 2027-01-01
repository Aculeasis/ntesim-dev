import { ARTWORK } from '../../domain/artwork';
const symbols: Record<string, string> = {
  info: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM12 11v6m0-10h.01',
  warning: 'M10.3 4a2 2 0 0 1 3.4 0l8 14a2 2 0 0 1-1.7 3H4a2 2 0 0 1-1.7-3ZM12 9v4m0 4h.01',
  chevrons: 'm6 5 6 6 6-6M6 13l6 6 6-6',
  error: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM9 9l6 6m0-6-6 6',
  characters: 'M16 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0M4 21a8 7 0 0 1 16 0',
  party:
    'M12 8a3.5 3.5 0 1 1-7 0 3.5 3.5 0 0 1 7 0M2 21v-1a6.5 6.5 0 0 1 13 0v1M16 5a3.5 3.5 0 0 1 0 7m1 2a6 6 0 0 1 5 6v1',
  filters:
    'M3 7h4m4 0h10M3 17h10m4 0h4M11 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0M17 17a2 2 0 1 1-4 0 2 2 0 1 1 4 0',
  targets: 'M20 12a8 8 0 1 1-16 0 8 8 0 1 1 16 0M12 1v6m0 10v6M1 12h6m10 0h6M10 12h4',
  actions: 'M13 2 4 14h7l-1 8 10-13h-8Z',
  stats: 'M4 21V10h3v11ZM11 21V3h3v18ZM18 21v-7h3v7Z',
  pencil: 'm4 16 12-12a2.83 2.83 0 0 1 4 4L8 20l-5 1Zm10-10 4 4',
  check: 'm5 12 4 4L19 6',
  close: 'M6 6l12 12M6 18 18 6',
  expand: 'm5 9 7 7 7-7',
  collapse: 'm5 15 7-7 7 7',
  teams: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
  folder: 'M3 19V5h6l2 3h10v11Z',
  document: 'M5 3h9l5 5v13H5zM14 3v6h5M9 13h6m-6 4h4',
  link: 'M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7L12 5M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7L12 19',
  download: 'M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4',
  copy: 'M9 9h11v12H9zM15 5V3H4v12h2',
  trash: 'M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15',
  plus: 'M4 12h16M12 4v16',
  play: 'M6 4v16l13-8Z',
  clock: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM12 6v6l4 2',
  moveLeft: 'M3 4v16M21 12H7m6-6-6 6 6 6',
  moveRight: 'M21 4v16M3 12h14m-6-6 6 6-6 6',

  hp: 'M12 3C9 8 5 11 5 16a7 7 0 0 0 14 0c0-5-4-8-7-13Z',
  atk: 'm4 20 4-4m-2-2 4 4m-1-7L18 3l3 3-8 9Z',
  def: 'M12 2 21 6v6c0 6-9 10-9 10S3 18 3 12V6Z',
  cr: 'm12 2 3 7 7 1-5 5 1 7-6-4-6 4 1-7-5-5 7-1Z',
  cd: 'm12 2 9 5v10l-9 5-9-5V7ZM3 7l18 10M21 7 3 17M12 2v20',
  energy: 'm14 2-9 12h7l-2 8 9-12h-7Z',
  dmg: 'M12 3 5 14l7 8 7-8Z',
  cartridge: 'M4 4h16v16H4Zm4 4v8h8V8Z',
  weapon: 'm5 20 4-4m-2-2 4 4m-1-7L18 3l3 3-8 9Z',
};
export function Icon({ name }: { name: string }) {
  return (
    <svg className="stat-icon" viewBox="0 0 24 24" aria-hidden="true">
      <path d={symbols[name] || symbols.dmg} />
    </svg>
  );
}
export function Artwork({
  category,
  id,
  alt,
  className = '',
}: {
  category: string;
  id?: string | null;
  alt: string;
  className?: string;
}) {
  const files = Object.hasOwn(ARTWORK, category) ? ARTWORK[category] : undefined;
  const file = files && Object.hasOwn(files, id ?? '') ? files[id ?? ''] : undefined;
  return file ? (
    <img
      className={className}
      src={`${import.meta.env?.BASE_URL ?? './'}assets/artwork/${file}`}
      alt={alt}
      loading="lazy"
    />
  ) : (
    <span className={`asset-placeholder ${className}`} role="img" aria-label={alt}>
      <Icon name={category === 'weapons' ? 'weapon' : 'cartridge'} />
    </span>
  );
}
