import { locale } from '../../domain/locale';
export const palette = ['#ca7ead', '#eadb37', '#6eafe2', '#65cdb6'];
export const elementColors: Record<string, string> = {
  Anima: '#62d8b1',
  Incantation: '#f45e88',
  Cosmos: '#e4e8d5',
  Chaos: '#a992e8',
  Lakshana: '#ecdb68',
  Psyche: '#64c4e5',
};
const numberFormatters = new Map<string, Intl.NumberFormat>();
function formatter(digits: number) {
  let cached = numberFormatters.get(locale + digits);
  if (!cached) {
    cached = new Intl.NumberFormat(locale, { maximumFractionDigits: digits });
    numberFormatters.set(locale + digits, cached);
  }
  return cached;
}

export const format = (value: number | null | undefined, digits = 0) =>
  value === null || value === undefined ? '—' : formatter(digits).format(value);
export const errorMessage = (value: unknown) =>
  value instanceof Error ? value.message : String(value);
