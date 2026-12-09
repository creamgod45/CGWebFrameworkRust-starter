// Route benchmark: loads every GET route in Chromium with Playwright and records, per run,
// the browser's Navigation/Paint timings plus the mean of a burst of plain HTTP requests
// (server render time without the browser).
//
//   node scripts/bench/routes.mjs --base http://localhost:8000 --label before --out benchmarks/data/before.json
//
// Options: --runs 10 (standard), --burst 20, --login (sign in through /runtime/login first,
// needed for /files; the demo login only exists with APP_DEBUG=true).
import { createRequire } from 'node:module';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { performance } from 'node:perf_hooks';

const require = createRequire(import.meta.url);
const { chromium } = require('playwright');

const args = Object.fromEntries(
    process.argv.slice(2).reduce((pairs, arg, index, all) => {
        if (!arg.startsWith('--')) return pairs;
        const next = all[index + 1];
        pairs.push([arg.slice(2), next && !next.startsWith('--') ? next : true]);
        return pairs;
    }, []),
);

const base = (args.base ?? 'http://localhost:8000').replace(/\/$/, '');
const runs = Number(args.runs ?? 10);
const burst = Number(args.burst ?? 20);
const label = args.label ?? 'run';
const out = args.out ?? `benchmarks/data/${label}.json`;
const routes = (args.routes ?? '/,/components,/runtime,/files').split(',');

const browser = await chromium.launch();
const context = await browser.newContext();

if (args.login) {
    const page = await context.newPage();
    await page.goto(`${base}/runtime`);
    await page
        .locator('form[action="/runtime/login"] button, form[action="/runtime/login"] [type=submit]')
        .first()
        .click();
    await page.waitForLoadState('load');
    await page.close();
}

async function browserRun(route) {
    const page = await context.newPage();
    const response = await page.goto(`${base}${route}`, { waitUntil: 'load' });
    const timing = await page.evaluate(() => {
        const [nav] = performance.getEntriesByType('navigation');
        const fcp = performance.getEntriesByName('first-contentful-paint')[0];
        return {
            ttfb: nav.responseStart - nav.requestStart,
            document: nav.responseEnd - nav.startTime,
            domContentLoaded: nav.domContentLoadedEventEnd - nav.startTime,
            load: nav.loadEventEnd - nav.startTime,
            fcp: fcp ? fcp.startTime : null,
            bytes: nav.transferSize,
        };
    });
    await page.close();
    return { status: response.status(), ...timing };
}

async function serverBurst(route) {
    const times = [];
    for (let i = 0; i < burst; i++) {
        const start = performance.now();
        const response = await context.request.get(`${base}${route}`);
        await response.body();
        times.push(performance.now() - start);
    }
    return times.reduce((sum, time) => sum + time, 0) / times.length;
}

const results = {};
for (const route of routes) {
    await browserRun(route);
    await serverBurst(route);

    const samples = [];
    for (let run = 1; run <= runs; run++) {
        const timing = await browserRun(route);
        const server = await serverBurst(route);
        samples.push({ run, ...timing, server });
        console.log(
            `${label} ${route} #${run}: status ${timing.status} ttfb ${timing.ttfb.toFixed(2)}ms load ${timing.load.toFixed(2)}ms server ${server.toFixed(2)}ms`,
        );
    }
    results[route] = samples;
}

await browser.close();

mkdirSync(dirname(out), { recursive: true });
writeFileSync(
    out,
    `${JSON.stringify({ label, base, runs, burst, recordedAt: new Date().toISOString(), results }, null, 2)}\n`,
);
console.log(`wrote ${out}`);
