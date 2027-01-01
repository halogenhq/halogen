<?php

declare(strict_types=1);

use Halogen\RichContent\ContentDocument;
use Halogen\RichContent\ContentHtml;
use Halogen\RichContent\ContentRules;
use Halogen\RichContent\MergeTags;
use Halogen\RichContent\RichContentExtension;
use Halogen\RichContent\RichContentRenderer;
use Halogen\RichContent\TextColor;
use Halogen\Tests\RichContent\MeetupCard;
use Halogen\Tests\TestCase;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\HtmlString;

uses(TestCase::class);

const REL = 'rel="noopener noreferrer"';

function editorRules(): ContentRules
{
    return new ContentRules(['meetup-card' => MeetupCard::class], hasMentions: true, mergeTags: ['first_name'], colors: ['brand'], schemes: ['webcal']);
}

it('keeps the elements that the editor writes, and the text of any other', function (string $given, string $kept) {
    expect((new ContentHtml(new ContentRules))->sanitize($given))->toBe($kept);
})->with([
    'marks' => ['<p><strong>a</strong><em>b</em><u>c</u><s>d</s><sub>e</sub><sup>f</sup><code>g</code><mark>h</mark><small>i</small></p>', '<p><strong>a</strong><em>b</em><u>c</u><s>d</s><sub>e</sub><sup>f</sup><code>g</code><mark>h</mark><small>i</small></p>'],
    'text as the editor escapes it' => ['<p>Tom &amp; Jerry&nbsp;&lt;3 "quoted" it\'s = + @</p>', '<p>Tom &amp; Jerry&nbsp;&lt;3 "quoted" it\'s = + @</p>'],
    'void elements' => ['<p>a<br/>b</p><hr>', '<p>a<br>b</p><hr>'],
    'a list' => ['<ol start="3" type="A"><li><p>x</p></li></ol>', '<ol start="3"><li><p>x</p></li></ol>'],
    'an unknown element' => ['<section><marquee>text</marquee></section>', 'text'],
    'a script and a style' => ['<p>Hi<script>alert(1)</script></p><style>p{}</style>', '<p>Hi</p>'],
    'a handler' => ['<img src="x.png" onerror="alert(1)">', '<img src="x.png">'],
    'an image' => ['<img src="/a.png" alt="A &quot;b&quot;" title="t" width="10" height="20" srcset="x 2x" loading="lazy">', '<img src="/a.png" alt="A &quot;b&quot;" title="t" width="10" height="20">'],
    'a table' => ['<table class="wide"><tbody><tr><th colspan="2" style="background: url(x)">M</th></tr><tr><td data-secret="1" rowspan="2" colwidth="80">5</td></tr></tbody></table>', '<table><tbody><tr><th colspan="2">M</th></tr><tr><td rowspan="2" colwidth="80">5</td></tr></tbody></table>'],
    'details' => ['<details open><summary onclick="x()">Why?</summary><div data-type="detailsContent" data-x="1"><p>S.</p></div></details>', '<details><summary>Why?</summary><div data-type="detailsContent"><p>S.</p></div></details>'],
    'a grid' => ['<div data-type="grid" data-cols="2"><div data-type="gridColumn"><p>a</p></div></div><div data-type="evil" data-cols="13">b</div>', '<div data-type="grid" data-cols="2"><div data-type="gridColumn"><p>a</p></div></div><div>b</div>'],
    'a lead' => ['<div class="lead other"><p>L</p></div><div class="leading">x</div>', '<div class="lead"><p>L</p></div><div>x</div>'],
    'styles' => ['<h2 style="text-align: center; position: fixed; background: url(//x)">T</h2><p style="width: expression(alert(1)); color: u\72l(x)">t</p>', '<h2 style="text-align:center">T</h2><p>t</p>'],
    'SVG and MathML' => ['<svg><a xlink:href="javascript:alert(1)"><text>x</text></a></svg><math><mi>y</mi></math>', '<a '.REL.'>x</a>y'],
    'a comment that hides an element' => ['<p>a<!--><img src=x onerror=alert(1)>--></p>', '<p>a<img src="x">--&gt;</p>'],
    'raw text that hides an element' => ['<noscript><p title="</noscript><img src=x onerror=alert(1)>"></p></noscript><textarea><img src=x onerror=alert(1)></textarea>', '<p></p>&lt;img src=x onerror=alert(1)&gt;'],
]);

it('links only to the schemes that run nothing', function (string $url, bool $isKept) {
    $rules = new ContentRules(schemes: ['webcal']);
    $href = $isKept ? 'href="'.str_replace('&', '&amp;', $url).'" ' : '';
    expect((new ContentHtml($rules))->sanitize('<a href="'.e($url).'" target="_top" rel="opener">x</a>'))->toBe("<a {$href}".REL.'>x</a>')
        ->and(ContentDocument::toHtml((new ContentDocument($rules))->sanitize(['type' => 'doc', 'content' => [['type' => 'text', 'text' => 'x', 'marks' => [['type' => 'link', 'attrs' => ['href' => $url]]]]]]), []))
        ->toBe($isKept ? '<a '.trim($href).'>x</a>' : 'x');
})->with([
    ['https://forge.test/a?b=1&c=2#d', true],
    ['http://forge.test', true],
    ['mailto:ann@forge.test', true],
    ['tel:+84123', true],
    ['/posts/1', true],
    ['#part', true],
    ['webcal://forge.test/a.ics', true],
    ['ftp://forge.test/a', false],
    ['javascript:alert(1)', false],
    ['JaVaScRiPt:alert(1)', false],
    ["java\tscript:alert(1)", false],
    ["\x01javascript:alert(1)", false],
    [' javascript:alert(1)', false],
    ['data:text/html,x', false],
    ['vbscript:x', false],
    ['blob:https://forge.test/x', false],
    ['file:///etc/passwd', false],
]);

it('takes no image from a scheme of its own', function () {
    $html = new ContentHtml(new ContentRules(schemes: ['webcal']));
    expect($html->sanitize('<img src="data:image/png;base64,AA"><img src="webcal://x.test/a"><img src="javascript:x">'))->toBe('<img><img><img>');
});

it('opens a link in a new tab where the editor asks', function () {
    expect((new ContentHtml(new ContentRules))->sanitize('<a href="https://forge.test" target="_blank">x</a>'))->toBe('<a href="https://forge.test" target="_blank" '.REL.'>x</a>');
});

it('refuses a link protocol that could run a script', function (string $scheme, bool $isTaken) {
    expect(ContentRules::schemeProblem($scheme) === null)->toBe($isTaken);
})->with([['webcal', true], ['git+ssh', true], ['javascript', false], ['vbscript', false], ['data', false], ['blob', false], ['file', false], ['Ftp', false], ['1x', false], ['', false]]);

it('keeps the nodes that the editor declares', function (string $given, string $kept) {
    $html = new ContentHtml(editorRules());
    expect($html->sanitize($given))->toBe($kept)->and($html->sanitize($kept))->toBe($kept);
})->with([
    'a text color' => ['<p><span data-color="brand" style="color: light-dark(#0369a1, #7dd3fc); position: fixed">a</span><span data-color="red">b</span></p>', '<p><span data-color="brand" style="color:light-dark(#0369a1, #7dd3fc)">a</span><span>b</span></p>'],
    'a block, by its class' => ['<div data-type="customBlock" data-id="meetup-card" data-config=\'{"meetup_id":7,"x":1}\' onclick="x()"></div>', '<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:7,&quot;note&quot;:null}"></div>'],
    'a block of another shape' => ['<div data-type="customBlock" data-id="meetup-card" data-config=\'{"meetup_id":"7; drop"}\'><p>gone</p></div><p>kept</p>', '<p>kept</p>'],
    'a block without its values' => ['<div data-type="customBlock" data-id="meetup-card" data-config="[]"></div><div data-type="customBlock" data-id="meetup-card"></div>', ''],
    'an unknown block' => ['<div data-type="customBlock" data-id="poll" data-config="{}"><p>gone</p></div><p>kept</p>', '<p>kept</p>'],
    'a config of no block' => ['<div data-config="{}"><p>gone</p></div>', ''],
    'a mention' => ['<p><span data-mention-suggestion-char="@" onclick="x()" data-label="Ann" data-id="1" data-type="mention">@Ann</span></p>', '<p><span data-type="mention" data-id="1" data-label="Ann" data-mention-suggestion-char="@">@Ann</span></p>'],
    'a mention of nobody' => ['<p><span data-type="mention" data-mention-suggestion-char="@">@Ann</span></p>', '<p><span>@Ann</span></p>'],
    'merge tags' => ['<p><span data-type="mergeTag" data-id="first_name">{{ First name }}</span><span data-type="mergeTag" data-id="password">{{ password }}</span></p>', '<p><span data-type="mergeTag" data-id="first_name">{{ First name }}</span><span>{{ password }}</span></p>'],
]);

it('keeps no node that the editor lacks', function () {
    $given = '<p><span data-type="mention" data-id="1" data-label="Ann">@Ann</span><span data-type="mergeTag" data-id="first_name">x</span></p><div data-type="customBlock" data-id="meetup-card" data-config=\'{"meetup_id":1}\'></div>';
    expect((new ContentHtml(new ContentRules))->sanitize($given))->toBe('<p><span>@Ann</span><span>x</span></p>');
});

it('tells content that shows nothing', function (string $content, bool $isBlank) {
    expect(ContentHtml::isBlank((new ContentHtml(editorRules()))->sanitize($content)))->toBe($isBlank);
})->with([
    ['', true], ['<p></p>', true], ['<p> &nbsp; </p><script>x</script>', true], ['<p>x</p>', false], ['<hr>', false],
    ['<p><img data-id="a.png"></p>', false], ['<div data-type="customBlock" data-id="meetup-card" data-config=\'{"meetup_id":1}\'></div>', false],
    ['<div data-type="customBlock" data-id="poll" data-config="{}"></div>', true],
]);

it('measures the text of content alone', function (string $html, ?array $document, int $length) {
    $rules = new ContentRules(hasMentions: true, mergeTags: ['first_name']);
    expect(ContentHtml::length((new ContentHtml($rules))->sanitize($html)))->toBe($length);
    if ($document !== null) {
        expect(ContentDocument::length((new ContentDocument($rules))->sanitize($document)))->toBe($length);
    }
})->with(function (): iterable {
    /** @var array{cases: list<array{name: string, html: string, document?: array<string, mixed>, length: int}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 3).'/conformance/vectors/rich-text-lengths.json'), true, flags: JSON_THROW_ON_ERROR);
    foreach ($vector['cases'] as $case) {
        yield $case['name'] => [$case['html'], $case['document'] ?? null, $case['length']];
    }
});

it('keeps the caption of an image, and nothing hostile in it', function (string $html, string $kept, ?string $detached) {
    $clean = (new ContentHtml(new ContentRules))->sanitize($html);
    expect($clean)->toBe($kept);
    if ($detached !== null) {
        expect(ContentHtml::attach($clean, fn (): null => null))->toBe($detached);
    }
})->with(function (): iterable {
    /** @var array{cases: list<array{name: string, html: string, keptHtml?: string, detachedHtml?: string}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 3).'/conformance/vectors/rich-text-captions.json'), true, flags: JSON_THROW_ON_ERROR);
    foreach ($vector['cases'] as $case) {
        yield $case['name'] => [$case['html'], $case['keptHtml'] ?? $case['html'], $case['detachedHtml'] ?? null];
    }
});

it('keeps the caption of an image in a document, and nothing hostile in it', function (array $document, array $kept, ?array $detached) {
    $clean = (new ContentDocument(new ContentRules))->sanitize($document);
    expect($clean)->toEqual($kept);
    if ($detached !== null) {
        expect(ContentDocument::attach($clean, fn (): null => null))->toEqual($detached);
    }
})->with(function (): iterable {
    /** @var array{cases: list<array{name: string, document?: array<string, mixed>, keptDocument?: array<string, mixed>, detachedDocument?: array<string, mixed>}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 3).'/conformance/vectors/rich-text-captions.json'), true, flags: JSON_THROW_ON_ERROR);
    foreach ($vector['cases'] as $case) {
        if (isset($case['document'])) {
            yield $case['name'] => [$case['document'], $case['keptDocument'] ?? $case['document'], $case['detachedDocument'] ?? null];
        }
    }
});

it('keeps the attributes of a figure that an extension declares', function () {
    $rules = new ContentRules(extensions: [RichContentExtension::make('wide')->element('figure', 'data-width')->node('figure', 'width')]);
    $html = '<figure data-width="full"><img src="/a.png"></figure>';
    $document = ['type' => 'doc', 'content' => [['type' => 'figure', 'attrs' => ['width' => 'full']]]];
    expect((new ContentHtml($rules))->sanitize($html))->toBe($html)
        ->and((new ContentDocument($rules))->sanitize($document))->toBe($document);
});

it('takes deep content without a limit of its length', function () {
    $content = str_repeat('<blockquote>', 5000).'<p>'.str_repeat('word ', 10000).'</p>';
    expect(strlen((new ContentHtml(new ContentRules))->sanitize($content)))->toBeGreaterThan(100_000);
});

it('keeps what the editor writes in a JSON document', function () {
    $document = (new ContentDocument(editorRules()))->sanitize(['type' => 'doc', 'content' => [
        ['type' => 'heading', 'attrs' => ['level' => 2, 'textAlign' => 'center', 'onclick' => 'x'], 'content' => [['type' => 'text', 'text' => 'Hi', 'marks' => [['type' => 'bold'], ['type' => 'link', 'attrs' => ['href' => 'javascript:x']], ['type' => 'textColor', 'attrs' => ['data-color' => 'red']]]]]],
        ['type' => 'script', 'content' => [['type' => 'text', 'text' => 'x']]],
        ['type' => 'image', 'attrs' => ['src' => 'javascript:x', 'alt' => 'a', 'id' => 'a.png', 'width' => 10, 'height' => '1px']],
        ['type' => 'paragraph', 'content' => [['type' => 'mergeTag', 'attrs' => ['id' => 'password']], ['type' => 'mention', 'attrs' => ['id' => 4, 'label' => 'Ann', 'x' => 1]], ['type' => 'text', 'text' => '']]],
        ['type' => 'customBlock', 'attrs' => ['id' => 'meetup-card', 'config' => ['meetup_id' => 7, 'x' => 1]]],
        ['type' => 'customBlock', 'attrs' => ['id' => 'meetup-card', 'config' => []]],
        ['type' => 'tableCell', 'attrs' => ['colspan' => 0, 'rowspan' => 2, 'colwidth' => [80, -1]]],
        ['type' => 'grid', 'attrs' => ['cols' => 13]],
    ]]);
    expect(json_decode((string) json_encode($document), true))->toBe(['type' => 'doc', 'content' => [
        ['type' => 'heading', 'attrs' => ['textAlign' => 'center', 'level' => 2], 'content' => [['type' => 'text', 'text' => 'Hi', 'marks' => [['type' => 'bold']]]]],
        ['type' => 'image', 'attrs' => ['alt' => 'a', 'id' => 'a.png', 'width' => 10]],
        ['type' => 'paragraph', 'content' => [['type' => 'mention', 'attrs' => ['id' => '4', 'label' => 'Ann']]]],
        ['type' => 'customBlock', 'attrs' => ['id' => 'meetup-card', 'config' => ['meetup_id' => 7, 'note' => null]]],
        ['type' => 'tableCell', 'attrs' => ['rowspan' => 2]],
        ['type' => 'grid'],
    ]])
        ->and((new ContentDocument(editorRules()))->sanitize('<p>x</p>'))->toBe(['type' => 'doc', 'content' => []])
        ->and(ContentDocument::isBlank(['type' => 'doc', 'content' => [['type' => 'paragraph']]]))->toBeTrue()
        ->and(ContentDocument::isBlank($document))->toBeFalse();
});

it('drops what a JSON document nests too deep', function () {
    $node = ['type' => 'text', 'text' => 'deep'];
    for ($depth = 0; $depth < 200; $depth++) {
        $node = ['type' => 'blockquote', 'content' => [$node]];
    }
    expect(json_encode((new ContentDocument(new ContentRules))->sanitize(['type' => 'doc', 'content' => [$node]])))->not->toContain('deep');
});

it('keeps what an extension declares', function () {
    $rules = new ContentRules(extensions: [RichContentExtension::make('callouts')->element('aside', 'data-tone')->node('callout', 'tone')->mark('spoiler', 'reveal')]);
    expect((new ContentHtml($rules))->sanitize('<aside data-tone="warning" onclick="x()">Mind</aside><marquee>gap</marquee>'))->toBe('<aside data-tone="warning">Mind</aside>gap')
        ->and((new ContentDocument($rules))->sanitize(['type' => 'doc', 'content' => [['type' => 'callout', 'attrs' => ['tone' => 'warning', 'x' => 1], 'content' => [['type' => 'text', 'text' => 'a', 'marks' => [['type' => 'spoiler', 'attrs' => ['reveal' => true]]]]]]]]))
        ->toBe(['type' => 'doc', 'content' => [['type' => 'callout', 'attrs' => ['tone' => 'warning'], 'content' => [['type' => 'text', 'text' => 'a', 'marks' => [['type' => 'spoiler', 'attrs' => ['reveal' => true]]]]]]]])
        ->and(RichContentExtension::make('x')->element('script')->problem())->toContain('<script>')
        ->and(RichContentExtension::make('x')->element('aside', 'onClick')->problem())->toContain('[onclick]');
});

it('renders the content for a page', function () {
    $renderer = RichContentRenderer::make()->customBlocks(MeetupCard::class)->mergeTagsUsing(fn (string $name): ?string => ['first_name' => '<b>Ann</b>'][$name] ?? null);
    $content = '<p onclick="x()">Hi <span data-type="mergeTag" data-id="first_name">x</span>, <span data-type="mergeTag" data-id="other">y</span></p>'
        .'<div data-type="customBlock" data-id="meetup-card" data-config=\'{"meetup_id":7,"note":"&lt;i&gt;"}\'></div><script>x</script>';
    expect($renderer->toHtml($content)->toHtml())->toBe('<p>Hi &lt;b&gt;Ann&lt;/b&gt;, {{ other }}</p><article>Meetup 7: &lt;i&gt;</article>')
        ->and($renderer->toHtml(null)->toHtml())->toBe('')
        ->and($renderer->toHtml(['type' => 'doc', 'content' => [
            ['type' => 'heading', 'attrs' => ['level' => 3], 'content' => [['type' => 'text', 'text' => 'A & b', 'marks' => [['type' => 'bold'], ['type' => 'textColor', 'attrs' => ['data-color' => 'red']]]]]],
            ['type' => 'orderedList', 'attrs' => ['start' => 3], 'content' => [['type' => 'listItem', 'content' => [['type' => 'mergeTag', 'attrs' => ['id' => 'first_name']]]]]],
            ['type' => 'customBlock', 'attrs' => ['id' => 'meetup-card', 'config' => ['meetup_id' => 7]]],
            ['type' => 'figure', 'content' => [['type' => 'image', 'attrs' => ['src' => '/a.png', 'alt' => 'Chairs']], ['type' => 'figcaption', 'content' => [['type' => 'text', 'text' => 'The room']]]]],
        ]])->toHtml())->toBe('<h3><strong><span data-color="red" style="color:light-dark(#dc2626, #f87171)">A &amp; b</span></strong></h3><ol start="3"><li>&lt;b&gt;Ann&lt;/b&gt;</li></ol><article>Meetup 7</article><figure><img src="/a.png" alt="Chairs"><figcaption>The room</figcaption></figure>');
});

it('puts the trusted HTML of a merge tag in as it is', function () {
    $renderer = RichContentRenderer::make()->mergeTagsUsing(fn (string $name): string|HtmlString|null => match ($name) {
        'items' => new HtmlString('<strong data-sum="2">2 &times; Hat</strong>'),
        'first_name' => '<b>Ann</b>',
        default => null,
    });
    $tag = fn (string $name): string => "<span data-type=\"mergeTag\" data-id=\"{$name}\">x</span>";
    expect($renderer->toHtml("<p>{$tag('items')}, {$tag('first_name')}, {$tag('other')}</p>")->toHtml())
        ->toBe('<p><strong data-sum="2">2 &times; Hat</strong>, &lt;b&gt;Ann&lt;/b&gt;, {{ other }}</p>');
});

it('fills the merge tags of a text with long runs of spaces', function () {
    $spaces = str_repeat(' ', 2_000_000);
    expect(MergeTags::fill("Hi {{ first_name }} {{{$spaces}}}", fn (): string => 'Ann'))->toBe("Hi Ann {{{$spaces}}}")
        ->and(MergeTags::firstUnknown("{{ a{$spaces}b {{ old }}", []))->toBe('old');
});

it('gives an attached image without a URL the one of its file', function () {
    config(['filesystems.disks.public.url' => 'https://forge.test/storage']);
    Storage::disk('local')->buildTemporaryUrlsUsing(fn (string $path): string => "https://forge.test/signed/{$path}");
    expect(RichContentRenderer::make()->fileAttachmentsDisk('public')->toHtml('<img alt="a" data-id="posts/a.png">')->toHtml())
        ->toBe('<img src="https://forge.test/storage/posts/a.png" data-id="posts/a.png" alt="a">')
        ->and(RichContentRenderer::make()->fileAttachmentsDisk('local')->toHtml('<img data-id="posts/a.png">')->toHtml())->toContain('https://forge.test/signed/posts/a.png');
});

it('takes a name and two CSS colors for a text color', function () {
    expect(TextColor::make('brand', '#b45309', '#fbbf24')->problem())->toBeNull()
        ->and(TextColor::make('a b', '#b45309', '#fbbf24')->problem())->not->toBeNull()
        ->and(TextColor::make('brand', 'red; position: fixed', '#fbbf24')->problem())->not->toBeNull();
});
