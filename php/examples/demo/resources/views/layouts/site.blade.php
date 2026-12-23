<!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta name="color-scheme" content="light dark">
        <link rel="icon" href="/favicon.ico">
        @yield('head')
        {{-- The magazine's pages outside the panels draw no frontend of their own, so their look is this sheet. --}}
        <style>
            :root {
                --background: #fafaf9;
                --card: #ffffff;
                --foreground: #151713;
                --muted: #62655d;
                --border: #e5e5e2;
                --primary: #181a15;
                --primary-foreground: #ffffff;
                --danger: #b71824;
                --ring: rgb(21 23 19 / 0.4);
            }

            @@media (prefers-color-scheme: dark) {
                :root {
                    --background: #10110f;
                    --card: #1b1c19;
                    --foreground: #f1f2ec;
                    --muted: #a1a49a;
                    --border: #2e302b;
                    --primary: #f1f2ec;
                    --primary-foreground: #10110f;
                    --danger: #f87171;
                    --ring: #c9f31d;
                }
            }

            *, ::before, ::after {
                box-sizing: border-box;
            }

            body {
                margin: 0;
                min-height: 100dvh;
                display: grid;
                place-items: center;
                padding: 1.5rem 1rem;
                background: var(--background);
                color: var(--foreground);
                font: 400 0.875rem / 1.5 ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif;
            }

            main {
                width: 100%;
                max-width: 24rem;
                display: flex;
                flex-direction: column;
                gap: 1.5rem;
            }

            .brand {
                display: flex;
                align-items: center;
                gap: 0.5rem;
                font-weight: 600;
                font-size: 1rem;
                color: var(--foreground);
                text-decoration: none;
            }

            .brand img {
                width: 2rem;
                height: 2rem;
            }

            h1 {
                margin: 0;
                font-size: 1.25rem;
                line-height: 1.75rem;
                font-weight: 600;
                letter-spacing: -0.01em;
            }

            h2 {
                margin: 0;
                font-size: 0.875rem;
                font-weight: 600;
            }

            p {
                margin: 0;
            }

            .muted {
                color: var(--muted);
            }

            .status {
                font-size: 0.75rem;
                font-weight: 600;
                letter-spacing: 0.08em;
                color: var(--muted);
            }

            .stack {
                display: flex;
                flex-direction: column;
                gap: 0.5rem;
            }

            .card {
                display: flex;
                flex-direction: column;
                gap: 1rem;
                padding: 1.5rem;
                border: 1px solid var(--border);
                border-radius: 0.75rem;
                background: var(--card);
            }

            label {
                font-weight: 500;
            }

            input[type='email'],
            input[type='password'] {
                width: 100%;
                height: 2.25rem;
                padding: 0 0.75rem;
                border: 1px solid var(--border);
                border-radius: 0.5rem;
                background: transparent;
                color: inherit;
                font: inherit;
            }

            input[type='checkbox'] {
                accent-color: var(--primary);
            }

            .check {
                display: flex;
                align-items: center;
                gap: 0.5rem;
                font-weight: 400;
            }

            button {
                height: 2.25rem;
                border: 0;
                border-radius: 0.5rem;
                background: var(--primary);
                color: var(--primary-foreground);
                font: inherit;
                font-weight: 500;
                cursor: pointer;
            }

            a {
                color: var(--primary);
                text-underline-offset: 4px;
            }

            :focus-visible {
                outline: 3px solid var(--ring);
                outline-offset: 2px;
            }

            [role='alert'] {
                color: var(--danger);
            }
        </style>
    </head>
    <body>
        <main>
            <a class="brand" href="{{ route('home') }}">
                <img src="/logo-mark.svg" alt="" width="32" height="32">
                The Forge
            </a>
            @yield('content')
        </main>
    </body>
</html>
