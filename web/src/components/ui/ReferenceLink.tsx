import { createContext, useContext, type ReactNode } from 'react';
export const ReferenceContext = createContext<(section: string) => void>(() => {});

export function ReferenceIcon({ size }: { size: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14" />
    </svg>
  );
}

export function ReferenceLink({ section, children }: { section: string; children: ReactNode }) {
  const open = useContext(ReferenceContext);
  return (
    <button
      type="button"
      className="text-button guide-link"
      aria-haspopup="dialog"
      onClick={() => open(section)}
    >
      {children}
    </button>
  );
}
