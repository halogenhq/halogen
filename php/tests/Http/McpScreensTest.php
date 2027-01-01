<?php

declare(strict_types=1);

use Halogen\Ai\AiAccess;
use Halogen\Ai\Grant;
use Halogen\Eloquent\Columns;
use Halogen\Events\AiToolCalled;
use Halogen\Events\AiToolOutcome;
use Halogen\Form\DatePicker;
use Halogen\Form\Form;
use Halogen\Mcp\Mcp;
use Halogen\Panels;
use Halogen\Schema\AiScope;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\Fixtures\Wire\WiredArticleResource;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Event;

uses(WireTestCase::class);

const DRAWS = ['extensions' => ['io.modelcontextprotocol/ui' => ['mimeTypes' => ['text/html;profile=mcp-app']]]];

/** @param list<array<string, mixed>> $parts */
function drawnScreen(string $token, array $parts): mixed
{
    return tool($token, 'show-screen', ['title' => 'The desk', 'parts' => $parts], client: DRAWS)->assertOk()->json('result');
}

it('says which part it refuses', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $refused = [
        'parts[0].resource' => ['type' => 'table', 'resource' => 'tags'],
        // Another tenant's.
        'parts[0].key' => ['type' => 'record', 'resource' => 'articles', 'key' => (string) $desk->foreign->id],
        'parts[0].type' => ['type' => 'chart', 'resource' => 'articles', 'chart' => 'bar', 'aggregate' => 'count', 'by' => 'section'],
        'parts[0].per_page' => ['type' => 'table', 'resource' => 'articles', 'per_page' => 25],
        'parts[0].columns[0]' => ['type' => 'table', 'resource' => 'articles', 'columns' => ['nope']],
    ];
    foreach ($refused as $path => $part) {
        $answer = drawnScreen($token, [$part]);

        expect(partOf($answer, 'isError'))->toBeTrue()
            ->and(partOf($answer, '_meta', 'halogenhq.dev/screen'))->toBeNull()
            ->and(partOf($answer, 'structuredContent', 'faults', 0, 'path'))->toBe($path);
    }
});

it('refuses a fourth part, and a token that reads nothing', function () {
    $desk = new Desk;
    $figures = ['type' => 'stats', 'stats' => [['label' => 'All', 'resource' => 'articles', 'aggregate' => 'count']]];

    expect(partOf(drawnScreen(WireTestCase::token($desk->ada), [$figures, $figures, $figures, $figures]), 'structuredContent', 'faults', 0, 'path'))->toBe('parts')
        ->and(mcp(WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Actions)), 'tools/list', client: DRAWS)->json('result.tools.*.name'))->not->toContain('show-screen');
});

it('tells how many records a card holds', function () {
    $desk = new Desk;
    Event::fake([AiToolCalled::class]);
    drawnScreen(WireTestCase::token($desk->ada), [
        ['type' => 'table', 'resource' => 'articles'],
        ['type' => 'record', 'resource' => 'articles', 'key' => (string) $desk->article->id],
        ['type' => 'stats', 'stats' => [['label' => 'All', 'resource' => 'articles', 'aggregate' => 'count']]],
    ]);

    Event::assertDispatched(AiToolCalled::class, fn (AiToolCalled $called): bool => [$called->tool, $called->resource, $called->records, $called->outcome] === ['show-screen', null, 2, AiToolOutcome::Answered]);
});

it('cuts a long text', function () {
    $desk = new Desk;
    $desk->article->forceFill(['title' => str_repeat('é', 3000)])->saveQuietly();
    $answer = drawnScreen(WireTestCase::token($desk->ada), [['type' => 'table', 'resource' => 'articles', 'columns' => ['title']]]);

    expect(partOf($answer, '_meta', 'halogenhq.dev/screen', 'data', 0, 'table', 'records', 'data', 0, 'title'))->toBe(str_repeat('é', 500).'…');
});

it('shows a date without its time as its picker does, in every time zone', function () {
    app()->instance(WiredArticleResource::class, new class extends ArticleResource
    {
        public function form(Columns $article): Form
        {
            return Form::make([DatePicker::make($article->printed_at)]);
        }

        public function ai(Columns $article): AiAccess
        {
            return AiAccess::read();
        }
    });
    $desk = new Desk;
    $answer = drawnScreen(WireTestCase::token($desk->ada), [['type' => 'record', 'resource' => 'articles', 'key' => (string) $desk->article->id]]);

    expect(partOf($answer, '_meta', 'halogenhq.dev/screen', 'data', 0, 'record', 'resource', 'infolist', 'components', 0))
        ->toMatchArray(['name' => 'printed_at', 'format' => 'date', 'timezone' => 'UTC']);
});

it('has no screens where the panel turns them off', function () {
    $token = WireTestCase::token(new Desk()->ada);
    app(Panels::class)->get('wire')->programs->mcp?->withoutScreens();

    expect(Mcp::make()->withoutScreens()->showsScreens)->toBeFalse()
        ->and(mcp($token, 'tools/list', client: DRAWS)->json('result.tools'))->toHaveCount(8)
        ->and(mcp($token, 'resources/read', ['uri' => 'ui://halogen/screen/0123456789abcdef/en'], DRAWS)->json('error.code'))->toBe(-32602);
});
