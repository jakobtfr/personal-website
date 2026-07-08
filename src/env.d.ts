/// <reference types="astro/client" />

interface Window {
  PagefindUI?: new (options: {
    element: string;
    showSubResults?: boolean;
  }) => object;
}

interface ImportMetaEnv {
  readonly PUBLIC_CONTACT_API_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
