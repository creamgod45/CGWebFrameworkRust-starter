import tailwindcss from '@tailwindcss/vite';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            'resources/js/cg/**',
            'resources/js/filedrop/**',
            'wiki/**',
        ],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // Verbatim copies from the PHP repository (scripts/sync-php-assets.py)...
        ignorePatterns: [
            '**/*.md',
            'resources/views/**',
            'resources/css/cg-component.css',
            'resources/css/filedrop.css',
            'resources/js/cg/**',
            'resources/js/filedrop/**',
            'resources/js/cg-lang.json',
            'crates/*/resources/**',
            'wiki/**',
            'crates/*/tests/fixtures/**',
        ],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/css/site.css', 'resources/js/site.js'],
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        tailwindcss(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
