import { useLayoutEffect, useRef } from 'react';
import reference from '../../../docs/NTE_DSL.md';
import { siteTools, type SiteWorkspace } from './siteTools';

type Registry = {
  registerTool(tool: object, options: { signal: AbortSignal }): void | Promise<void>;
};

export function useSiteTools(workspace: SiteWorkspace) {
  const latest = useRef(workspace);
  useLayoutEffect(() => {
    latest.current = workspace;
  });
  useLayoutEffect(() => {
    const controller = new AbortController();
    const register = async () => {
      const manager = (window as Window & { toolManager?: Registry }).toolManager;
      const registry = manager ?? (document as Document & { modelContext?: Registry }).modelContext;
      if (typeof registry?.registerTool !== 'function') return;
      const tools = siteTools(() => latest.current, reference.content);
      await Promise.all(
        tools.map(async ({ name, execute, ...properties }) => {
          // The draft ToolManager groups metadata. Chromium and Site tools use flat fields.
          const metadata = manager
            ? { naturalLanguageProperties: { ...properties, outputSchema: { type: 'object' } } }
            : properties;
          return registry.registerTool(
            { name, execute, ...metadata },
            { signal: controller.signal },
          );
        }),
      );
    };
    void register().catch(() => controller.abort());
    return () => controller.abort();
  }, []);
}
