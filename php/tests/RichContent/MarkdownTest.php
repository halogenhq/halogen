<?php

declare(strict_types=1);

use Halogen\Form\Markdown;

it('keeps the HTML that a rich editor may write in a line of Markdown', function (string $source, string $html) {
    expect(Markdown::make($source)->toHtml())->toBe($html);
})->with([
    'emphasis' => ['Set on **import** <em>once</em>', 'Set on <strong>import</strong> <em>once</em>'],
    'a link' => ['[Guide](https://forge.test/a)', '<a href="https://forge.test/a" rel="noopener noreferrer nofollow">Guide</a>'],
    'a script' => ['Read <script>steal()</script>this', 'Read this'],
    'a handler' => ['<strong onclick="steal()">Read</strong>', '<strong>Read</strong>'],
    'a link that runs script' => ['[Win](javascript:steal())', '<a rel="noopener noreferrer nofollow">Win</a>'],
]);
