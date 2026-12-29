import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import BarApp from './BarApp';
import LauncherApp from './LauncherApp';
import './index.css';

const hash = window.location.hash;

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    {hash === '#launcher' ? <LauncherApp /> : hash === '#bar' ? <BarApp /> : <App />}
  </React.StrictMode>
);
