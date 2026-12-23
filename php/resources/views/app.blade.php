<!DOCTYPE html>
<html lang="{{ $locale }}" dir="{{ $direction }}" @class(['h-full', 'dark' => $appearance->isDark]) data-appearance="{{ $appearance->mode->value }}">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
        <meta property="csp-nonce" nonce="{{ Vite::cspNonce() }}">
        @if ($imports !== null)
            <script type="importmap" nonce="{{ Vite::cspNonce() }}">{!! $imports !!}</script>
        @endif
        <link rel="stylesheet" href="{{ $bundle->versionedUrl('fonts.css') }}">
        <link rel="stylesheet" href="{{ $bundle->versionedUrl('app.css') }}">
        @foreach ($stylesheets as $url)
            <link rel="stylesheet" href="{{ $url }}">
        @endforeach
        @foreach ($preloads as $url)
            <link rel="modulepreload" href="{{ $url }}" nonce="{{ Vite::cspNonce() }}">
        @endforeach
        <script type="module" src="{{ $bundle->versionedUrl('app.js') }}" nonce="{{ Vite::cspNonce() }}"></script>
        @foreach ($prefetches as $url)
            <link rel="prefetch" as="script" crossorigin href="{{ $url }}" nonce="{{ Vite::cspNonce() }}">
        @endforeach
        @inertiaHead
    </head>
    <body class="h-full antialiased">
        @inertia
    </body>
</html>
