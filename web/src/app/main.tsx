import { ReferenceProvider } from '../features/editor/LanguageReference';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import '../styles/studio.css';
import '../styles/playback.css';
import '../styles/studio-report.css';
import '../styles/studio-workspace.css';
import '../styles/studio-shell.css';
import '../styles/studio-choices.css';
const root = document.getElementById('root');
if (!root) throw new Error('Missing application root.');
createRoot(root).render(
  <ReferenceProvider>
    <App />
  </ReferenceProvider>,
);
