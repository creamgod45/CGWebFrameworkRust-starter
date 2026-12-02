import { defineConfig } from 'vitepress';

/*
 * Both languages share one structure: same paths, English under /en/.
 * When adding a page, add it on both sides and give it a zh and an en title.
 */
const pages = [
    ['quick-start', '快速上手', 'Quick Start'],
    ['components', '使用元件', 'Using Components'],
    ['render', '片段渲染', 'Render Fragments'],
    ['linker', 'Linker', 'Linker'],
    ['sync', '跟 PHP 專案同步', 'Syncing with PHP'],
    ['limitations', '與 PHP 版的差異', 'Differences from PHP'],
];

function sidebarFor(lang, prefix) {
    return [
        {
            text: lang === 'zh' ? '文件' : 'Guide',
            items: pages.map(([path, zh, en]) => ({ text: lang === 'zh' ? zh : en, link: prefix + path })),
        },
    ];
}

function navFor(lang, prefix) {
    const t = (zh, en) => (lang === 'zh' ? zh : en);

    return [
        { text: t('快速上手', 'Quick Start'), link: prefix + 'quick-start' },
        { text: t('元件', 'Components'), link: prefix + 'components' },
        { text: t('片段渲染', 'Render'), link: prefix + 'render' },
        { text: 'Linker', link: prefix + 'linker' },
    ];
}

export default defineConfig({
    // GitHub Pages project sites live at https://<user>.github.io/<repo>/, so they need a base.
    // Locally WIKI_BASE is unset ('/'); CI passes /<repo>/.
    base: process.env.WIKI_BASE || '/',
    title: 'cg-component for Laravel Rust',
    cleanUrls: true,
    // The quick start points at the local dev server.
    ignoreDeadLinks: [/^https?:\/\/localhost/],
    lastUpdated: true,

    locales: {
        root: {
            label: '繁體中文',
            lang: 'zh-TW',
            description: 'cg-component 元件框架的 Laravel for Rust 版本',
            themeConfig: {
                nav: navFor('zh', '/'),
                sidebar: sidebarFor('zh', '/'),
                outline: { level: [2, 3], label: '本頁目錄' },
                docFooter: { prev: '上一頁', next: '下一頁' },
                lastUpdatedText: '最後更新',
                langMenuLabel: '切換語言',
                returnToTopLabel: '回到頂端',
                sidebarMenuLabel: '選單',
                darkModeSwitchLabel: '外觀',
            },
        },
        en: {
            label: 'English',
            lang: 'en-US',
            link: '/en/',
            description: 'The cg-component framework on Laravel for Rust',
            themeConfig: {
                nav: navFor('en', '/en/'),
                sidebar: sidebarFor('en', '/en/'),
                outline: { level: [2, 3], label: 'On this page' },
                docFooter: { prev: 'Previous', next: 'Next' },
                lastUpdatedText: 'Last updated',
            },
        },
    },

    themeConfig: {
        search: {
            provider: 'local',
            options: {
                locales: {
                    root: {
                        translations: {
                            button: { buttonText: '搜尋', buttonAriaLabel: '搜尋' },
                            modal: {
                                noResultsText: '找不到結果',
                                resetButtonTitle: '清除',
                                footer: { selectText: '選擇', navigateText: '切換', closeText: '關閉' },
                            },
                        },
                    },
                },
            },
        },
        socialLinks: [{ icon: 'github', link: 'https://github.com/creamgod45/CGWebFrameworkRust-starter' }],
    },
});
