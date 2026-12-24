<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{{ $post->title }} · {{ $publication->name }}</title>
    @if ($post->excerpt !== null)
        <meta name="description" content="{{ $post->excerpt }}">
    @endif
    @if ($structuredData !== null)
        <script type="application/ld+json">{{ $structuredData }}</script>
    @endif
</head>
<body>
    <article>
        <header>
            <p>{{ $publication->name }}</p>
            <h1>{{ $post->title }}</h1>
            @if ($post->excerpt !== null)
                <p>{{ $post->excerpt }}</p>
            @endif
            @if ($post->user !== null)
                <p>By {{ $post->user->name }}</p>
            @endif
        </header>
        {{ $content }}
    </article>
</body>
</html>
