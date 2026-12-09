import assert from 'node:assert/strict';
import {once} from 'node:events';
import {mkdir} from 'node:fs/promises';
import {chromium} from 'playwright';
import {buildSite} from './build.mjs';
import {createPreviewServer} from './dev.mjs';

await buildSite();
const server = createPreviewServer().listen(0, '127.0.0.1');
await once(server, 'listening');
const origin = `http://127.0.0.1:${server.address().port}`;
const releases = 'https://github.com/VitorCesarinoMarchese/PlumCrate/releases';
const version = 'v0.0.1-alpha.5';
const releaseUrl = `${releases}/download/${version}/plumcrate-0.0.1-alpha.5-x86_64.AppImage`;
const captureDirectory = new URL('../.impeccable/review/website-redesign/', import.meta.url);
let browser;
let checked = 0;
try {
  browser = await chromium.launch();
  for (const javaScriptEnabled of [false, true]) {
    for (const width of [1440, 390]) {
      const context = await browser.newContext({javaScriptEnabled, viewport: {width, height: width === 390 ? 900 : 1180}});
      await context.route('**/api/release', route => route.fulfill({json: {
        available: true, prerelease: true, version, url: releaseUrl,
      }}));
      const page = await context.newPage();
      const errors = [];
      page.on('pageerror', error => errors.push(error.message));
      for (const path of ['/', '/guide', '/pt-br', '/pt-br/guide']) {
        const response = await page.goto(origin + path, {waitUntil: 'networkidle'});
        assert.equal(response.status(), 200, path);
        const language = path.startsWith('/pt-br') ? 'pt-BR' : 'en';
        if (path.endsWith('/guide') && width === 390) {
          assert.equal(await page.locator('.guide-contents details').getAttribute('open'), null);
          assert.equal(await page.locator('.guide-contents a').first().isVisible(), false);
        }
        if (!path.endsWith('/guide')) {
          assert.equal(await page.locator('[data-download]').count(), 3);
          assert.ok(await page.locator('#app-picture source[media]').count(), 'Mobile needs a focused screenshot');
        }
        assert.equal(await page.locator('html').getAttribute('lang'), language);
        assert.match(await page.title(), /PlumCrate.*Linux|PlumCrate.*The Sims 4/);
        assert.equal(await page.locator('link[rel="canonical"]').getAttribute('href'), `https://plumcrate.vercel.app${path}`);
        assert.equal(await page.locator('.languages a').count(), 2);
        assert.equal(await page.locator('.languages [aria-current="true"]').getAttribute('data-lang'), language);
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, `${path} overflows at ${width}px`);
        const screenshot = page.locator('main img').first();
        await screenshot.scrollIntoViewIfNeeded();
        await screenshot.evaluate(image => image.decode());
        assert.ok(await screenshot.evaluate(image => image.naturalWidth > 0), `${path} image`);
        const alternate = language === 'en' ? 'pt-BR' : 'en';
        await page.locator(`.languages a[data-lang="${alternate}"]`).click();
        assert.equal(await page.locator('html').getAttribute('lang'), alternate);
        if (javaScriptEnabled) {
          await page.goto(origin + path, {waitUntil: 'networkidle'});
          if (!path.endsWith('/guide')) {
            if (width === 390) {
              await page.locator('#features').scrollIntoViewIfNeeded();
              await page.locator('.header-download').waitFor();
            }
            for (const link of await page.locator('[data-download]').all()) {
              assert.equal(await link.getAttribute('href'), releaseUrl);
            }
            assert.match(await page.locator('.release-status').textContent(), /Linux x86-64/);
            await page.locator('[data-screen="dark"]').click();
            const img = page.locator('#app-image');
            await img.evaluate(image => image.decode());
            assert.ok((await img.evaluate(image => image.currentSrc)).endsWith(width === 390 ? 'library-dark-mobile.webp' : 'library-dark.webp'));
            await page.locator('[data-screen="settings"]').click();
            assert.equal(await img.getAttribute('src'), '/assets/settings.webp');
            await page.locator('[data-screen="light"]').click();
          }
          await mkdir(captureDirectory, {recursive: true});
          await page.locator('img').evaluateAll(images => {
            for (const image of images) image.loading = 'eager';
            return Promise.all(images.map(image => image.decode()));
          });
          await page.evaluate(() => window.scrollTo(0, 0));
          const label = path === '/' ? 'home' : path.slice(1).replaceAll('/', '-');
          const device = width === 390 ? 'mobile' : 'desktop';
          const pathFor = suffix => new URL(`plumcrate-${label}-${device}${suffix}.png`, captureDirectory).pathname;
          await page.screenshot({path: pathFor('')});
          if (path === '/') await page.screenshot({path: pathFor('-full'), fullPage: true});
        }
        checked++;
      }
      if (javaScriptEnabled) {
        await page.goto(`${origin}/guide?lang=pt-BR#import`);
        await page.waitForURL('**/pt-br/guide#import');
        await page.locator('.languages a[data-lang="en"]').click();
        await page.waitForURL('**/guide#import');
        if (width === 390) {
          await page.locator('.guide-contents summary').click();
          assert.equal(await page.locator('.guide-contents a').first().isVisible(), true);
          await page.locator('.guide-contents a[href="#trash"]').click();
          await page.waitForURL('**/guide#trash');
          assert.equal(await page.locator('.guide-contents details').getAttribute('open'), null);
        }
        await context.unroute('**/api/release');
        await context.route('**/api/release', route => route.fulfill({status: 503, json: {available: false}}));
        await page.goto(origin, {waitUntil: 'networkidle'});
        assert.match(await page.locator('.release-status').textContent(), /Could not check GitHub/);
        for (const link of await page.locator('[data-download]').all()) {
          assert.equal(await link.getAttribute('href'), releases);
        }
      }
      assert.deepEqual(errors, [], 'No browser JavaScript errors');
      await context.close();
    }
  }
  console.log(`Verified ${checked} page/language/viewport combinations, language navigation, legacy links, responsive screenshots, guide contents, and release links.`);
} finally {
  await browser?.close();
  await new Promise(resolve => server.close(resolve));
}
