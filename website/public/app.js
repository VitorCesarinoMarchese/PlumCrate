import {initializeNavigation} from './site-navigation.js';

const releases = 'https://github.com/VitorCesarinoMarchese/PlumCrate/releases';
const portuguese = document.documentElement.lang === 'pt-BR';
initializeNavigation();

async function showRelease() {
  const status = document.querySelector('.release-status');
  try {
    const response = await fetch('/api/release');
    if (!response.ok) throw new Error('Release lookup failed');
    const release = await response.json();
    if (release.available === false) {
      status.textContent = portuguese ? 'Nenhum AppImage publicado ainda.' : 'No AppImage published yet.';
      return;
    }
    if (release.available !== true || typeof release.version !== 'string'
        || !release.url?.startsWith(`${releases}/download/`)) {
      throw new Error('Invalid release');
    }

    for (const link of document.querySelectorAll('[data-download]')) {
      link.href = release.url;
      link.querySelector('span').textContent = portuguese ? 'Baixar AppImage' : 'Download AppImage';
    }
    const prerelease = portuguese ? 'Pré-lançamento' : 'Early alpha';
    status.textContent = `${release.version} · Linux x86-64${release.prerelease ? ` · ${prerelease}` : ''}`;
  } catch {
    status.textContent = portuguese
      ? 'Não foi possível consultar o GitHub. Veja as versões no link.'
      : 'Could not check GitHub. Browse releases using the link.';
  }
}

const screens = {
  light: {
    asset: 'library-light',
    crop: true,
    alt: ['PlumCrate light library with mod covers and on/off switches', 'Biblioteca clara do PlumCrate, com capas dos mods e interruptores'],
  },
  dark: {
    asset: 'library-dark',
    crop: true,
    alt: ['PlumCrate dark library with mod covers and on/off switches', 'Biblioteca escura do PlumCrate, com capas dos mods e interruptores'],
  },
  settings: {
    asset: 'settings',
    crop: false,
    alt: ['PlumCrate settings with appearance controls', 'Configurações do PlumCrate com opções de aparência'],
  },
};
const screenshotControls = document.querySelector('.screens');
const image = document.querySelector('#app-image');
const mobile = document.querySelector('#app-image-mobile');
const link = document.querySelector('#image-link');
const buttons = screenshotControls.querySelectorAll('button');
for (const button of buttons) {
  button.addEventListener('click', () => {
    const screen = screens[button.dataset.screen];
    const source = `/assets/${screen.asset}.webp`;
    mobile.srcset = screen.crop ? `/assets/${screen.asset}-mobile.webp` : source;
    mobile.width = screen.crop ? 565 : 1440;
    mobile.height = screen.crop ? 350 : 1000;
    link.classList.toggle('full-image', !screen.crop);
    image.src = source;
    image.alt = screen.alt[portuguese ? 1 : 0];
    link.href = source;
    for (const control of buttons) control.setAttribute('aria-pressed', String(control === button));
  });
}
screenshotControls.hidden = false;
showRelease();

new IntersectionObserver(([entry]) => {
  document.body.classList.toggle('hero-download-outside', entry.boundingClientRect.bottom < entry.rootBounds.top);
}).observe(document.querySelector('.download'));
