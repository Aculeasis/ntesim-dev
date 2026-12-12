import { createContext, useContext, type ReactNode } from 'react';
export const ReferenceContext = createContext<(section: string) => void>(() => {});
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
