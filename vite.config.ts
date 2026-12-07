import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            '.agents/**',
            '.gemini/**',
        ],
        options: { denyWarnings: false, typeAware: false, typeCheck: false },
    },
    fmt: {
        printWidth: 100,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: [
            '**/*.md',
            'resources/views/**',
            'resources/js/components/ui/**',
            '.agents/**',
            '.gemini/**',
            '.github/**',
        ],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/js/app.ts'],
            ssr: 'resources/js/ssr.ts',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        tailwindcss(),
        vue({
            template: {
                transformAssetUrls: {
                    base: null,
                    includeAbsolute: false,
                },
            },
        }),
    ]),
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
