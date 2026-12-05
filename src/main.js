import '@fontsource-variable/inter';
import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/600.css';
import './styles.css';
import { pages, sections } from 'virtual:pages';
import { mountApp } from './app.js';

mountApp(document.getElementById('app'), { pages, sections });
