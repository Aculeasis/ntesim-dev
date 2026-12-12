import { ReferenceProvider } from '../features/editor/LanguageReference';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import '../styles/studio.css';
const root = document.getElementById('root');
if (!root) throw new Error('Missing application root.');
createRoot(root).render(
  <ReferenceProvider>
    <App />
  </ReferenceProvider>,
);
