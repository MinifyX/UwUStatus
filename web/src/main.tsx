import { loadNyuPoses } from '@uwusuite/design';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import './styles/index.css';

// Nyu's painted poses come from the server (/nyu/, only in the official image). Without them the
// app simply shows no Nyu.
void loadNyuPoses('/nyu/', { app: 'lampe' });

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
