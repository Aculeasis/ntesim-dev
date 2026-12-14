/// <reference path="../../cache/web/node_modules/vite/client.d.ts" />

declare const __STUDIO_BUILD__: import('./app/BuildIdentity').StudioBuild;

declare module '*?locale-url' {
  const url: string;
  export default url;
}

declare module '*NTE_DSL.md' {
  const reference: ReturnType<typeof import('../reference').buildReference>;
  export default reference;
}
