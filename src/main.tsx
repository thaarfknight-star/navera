import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import LauncherApp from './LauncherApp';
import './index.css';

const isLauncher = window.location.hash === '#launcher';

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    {isLauncher ? <LauncherApp /> : <App />}
  </React.StrictMode>
);
