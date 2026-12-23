<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <meta name="robots" content="noindex">
    <title>{{ $post->title }} · The Forge</title>
</head>
<body>
    <article>
        <header>
            <p>Preview</p>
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
