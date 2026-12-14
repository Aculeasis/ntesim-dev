import { useEffect, useState, type ReactNode } from 'react';
import { ChoicePopover } from '../components/ui/ChoicePopover';
import { locale, tr, type LanguagePack } from '../domain/locale';
import { activateLanguage } from '../domain/localization';
import russian from '../locales/ru/locale-ru.ts?locale-url';
import simplifiedChinese from '../locales/zh-CN/locale-zh-CN.ts?locale-url';
import japanese from '../locales/ja/locale-ja.ts?locale-url';

const preference = 'ntesim.language';
interface Language {
  name: string;
  flag?: ReactNode;
  url?: string;
  retries?: number;
}

async function loadLanguage(language: Language): Promise<LanguagePack | undefined> {
  if (!language.url) return;
  // Browsers remember rejected imports. Change module identity on retry without
  // changing the HTTP request or its offline cache key.
  const url = language.url + (language.retries ? '#retry-' + language.retries : '');
  try {
    return (await import(/* @vite-ignore */ url)).default;
  } catch (error) {
    language.retries = (language.retries ?? 0) + 1;
    throw error;
  }
}

const languages: Record<string, Language> = {
  en: {
    name: 'English',
    flag: (
      <svg viewBox="0 0 24 16" aria-hidden="true">
        <path fill="#012169" d="M0 0h24v16H0z" />
        <path stroke="white" strokeWidth="3" d="M0 0l24 16M0 16L24 0" />
        <path stroke="#c8102e" strokeWidth="1.25" d="M-1 0l12 8m2 0 12 8M1 16l12-8m-2 0 12-8" />
        <path stroke="white" strokeWidth="5" d="M12 0v16M0 8h24" />
        <path stroke="#c8102e" strokeWidth="3" d="M12 0v16M0 8h24" />
      </svg>
    ),
  },
  ru: {
    name: 'Русский',
    flag: (
      <svg viewBox="0 0 24 16" aria-hidden="true">
        <path fill="white" d="M0 0h24v6H0z" />
        <path fill="#0039a6" d="M0 5.33h24v6H0z" />
        <path fill="#d52b1e" d="M0 10.67h24V16H0z" />
      </svg>
    ),
    url: russian,
  },
  'zh-CN': {
    name: '简体中文',
    flag: (
      <svg viewBox="0 0 30 20" aria-hidden="true">
        <path fill="#de2910" d="M0 0h30v20H0z" />
        <g fill="#ffde00">
          <path d="M5 2l1.76 5.43-4.61-3.36h5.7L3.24 7.43z" />
          <path d="M10 1l.59 1.81-1.54-1.12h1.9L9.41 2.81z" transform="rotate(23 10 2)" />
          <path d="M12 3l.59 1.81-1.54-1.12h1.9L11.41 4.81z" transform="rotate(46 12 4)" />
          <path d="M12 6l.59 1.81-1.54-1.12h1.9L11.41 7.81z" transform="rotate(-2 12 7)" />
          <path d="M10 8l.59 1.81-1.54-1.12h1.9L9.41 9.81z" transform="rotate(21 10 9)" />
        </g>
      </svg>
    ),
    url: simplifiedChinese,
  },
  ja: {
    name: '日本語',
    flag: (
      <svg viewBox="0 0 30 20" aria-hidden="true">
        <path fill="white" d="M0 0h30v20H0z" />
        <circle cx="15" cy="10" r="6" fill="#bc002d" />
      </svg>
    ),
    url: japanese,
  },
};

function initialLanguage() {
  try {
    const code = localStorage.getItem(preference);
    if (code && Object.hasOwn(languages, code)) return code;
  } catch {
    /* Preferences are optional. */
  }
  return 'en';
}

export function useLanguage() {
  const [{ selected, remember }, select] = useState(() => ({
    selected: initialLanguage(),
    remember: false,
  }));
  const [anchor, open] = useState<HTMLButtonElement | null>(null);
  const [, refresh] = useState(locale);
  const [failed, fail] = useState(false);
  useEffect(() => {
    let current = true;
    async function apply() {
      const installing =
        import.meta.env.PROD && 'serviceWorker' in navigator && !navigator.serviceWorker.controller;
      try {
        const { url } = languages[selected];
        const data = await loadLanguage(languages[selected]);
        if (!current) return;
        activateLanguage(selected, data);
        document.documentElement.lang = selected;
        refresh(selected);
        // A saved language can load before the first worker controls this page.
        if (url && installing) {
          void navigator.serviceWorker.ready
            .then(({ active }) => active?.postMessage({ type: 'CACHE_LANGUAGE', url }))
            .catch(() => {});
        }
      } catch {
        if (current) {
          fail(true);
          select({ selected: locale, remember: false });
        }
        return;
      }
      if (remember) {
        try {
          localStorage.setItem(preference, selected);
        } catch {
          /* Session only. */
        }
      }
    }
    void apply();
    return () => {
      current = false;
    };
  }, [selected, remember]);
  function choose(code: string) {
    open(null);
    fail(false);
    select({ selected: code, remember: true });
  }

  return (
    <div className="language-choice">
      {failed && <span role="alert">{tr('Language unavailable')}</span>}
      <button
        type="button"
        className="language-picker"
        title={languages[selected].name}
        aria-label={tr('Language') + ' · ' + languages[selected].name}
        aria-haspopup="dialog"
        aria-expanded={!!anchor}
        onClick={(event) => open(anchor ? null : event.currentTarget)}
      >
        {languages[selected].flag ?? selected.toUpperCase()}
      </button>
      {anchor && (
        <ChoicePopover
          className="language-options"
          label={tr('Language')}
          anchor={anchor}
          align="end"
          onClose={() => open(null)}
        >
          {Object.entries(languages).map(([code, { name, flag }]) => (
            <button
              type="button"
              key={code}
              lang={code}
              aria-pressed={selected === code}
              onClick={() => choose(code)}
            >
              {flag ?? code.toUpperCase()}
              {name}
            </button>
          ))}
        </ChoicePopover>
      )}
    </div>
  );
}
