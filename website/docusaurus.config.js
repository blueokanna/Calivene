// @ts-check
// Note: type annotations allow type checking and IDEs autocompletion

const lightCodeTheme = require('prism-react-renderer/themes/github');
const darkCodeTheme = require('prism-react-renderer/themes/dracula');

/** @type {import('@docusaurus/types').Config} */
const config = {
    title: 'Calivene',
    tagline: 'Rust bindings for Dart and Flutter',
    url: 'https://blueokanna.github.io',
    baseUrl: '/Calivene/',
    favicon: 'calivene-mark.svg',
    onBrokenLinks: 'throw',
    onBrokenMarkdownLinks: 'warn',
    staticDirectories: ['static'],

    // GitHub pages deployment config.
    // If you aren't using GitHub pages, you don't need these.
    organizationName: 'blueokanna',
    projectName: 'Calivene',

    // https://docusaurus.io/docs/api/docusaurus-config#trailingSlash
    // https://github.com/facebook/docusaurus/issues/3372
    trailingSlash: false,

    // Even if you don't use internalization, you can use this field to set useful
    // metadata like html lang. For example, if your site is Chinese, you may want
    // to replace "en" with "zh-Hans".
    i18n: {
        defaultLocale: 'en',
        locales: ['en'],
    },

    markdown: {
        mermaid: true,
    },
    themes: ['@docusaurus/theme-mermaid'],

    presets: [
        [
            'classic',
            /** @type {import('@docusaurus/preset-classic').Options} */
            ({
                docs: {
                    sidebarPath: require.resolve('./sidebars.js'),
                    // Please change this to your repo.
                    // Remove this to remove the "edit this page" links.
                    editUrl: 'https://github.com/blueokanna/Calivene/tree/main/website/',
                    // https://docusaurus.io/docs/docs-introduction#docs-only-mode
                    routeBasePath: '/',
                },
                blog: false,
                theme: {
                    customCss: require.resolve('./src/css/custom.css'),
                },
            }),
        ],
    ],

    themeConfig:
    /** @type {import('@docusaurus/preset-classic').ThemeConfig} */
        ({
            docs: {
                sidebar: {
                    autoCollapseCategories: true,
                },
            },
            navbar: {
                title: 'Calivene',
                logo: {
                    alt: 'Calivene',
                    src: 'calivene-mark.svg',
                },
                items: [
                    // TODO
                    // {
                    //     type: 'doc',
                    //     docId: 'intro',
                    //     position: 'left',
                    //     label: 'Doc',
                    // },
                    // {to: '/blog', label: 'Blog', position: 'left'},
                    {
                        href: 'https://github.com/blueokanna/Calivene',
                        label: 'GitHub',
                        position: 'right',
                    },
                ],
            },
            image: 'logo_github_social.png',
            prism: {
                theme: lightCodeTheme,
                darkTheme: darkCodeTheme,
                defaultLanguage: "dart",
                additionalLanguages: ["dart", "cpp", "yaml", "toml", "rust", "kotlin"],
            },
        }),

    plugins: [
        // https://github.com/facebook/docusaurus/issues/3272
        function (context, options) {
            return {
                name: 'webpack-configuration-plugin',
                configureWebpack(config, isServer, utils) {
                    return {
                        resolve: {
                            symlinks: false,
                        }
                    };
                }
            };
        },
        // https://dev.to/sajclarke_62/using-tailwindcss-v3-in-docusaurus-in-5-steps-5c26
        async function myPlugin(context, options) {
            return {
                name: "docusaurus-tailwindcss",
                configurePostCss(postcssOptions) {
                    // Appends TailwindCSS and AutoPrefixer.
                    postcssOptions.plugins.push(require("tailwindcss"));
                    postcssOptions.plugins.push(require("autoprefixer"));
                    return postcssOptions;
                },
            };
        },
    ],
};

module.exports = config;
