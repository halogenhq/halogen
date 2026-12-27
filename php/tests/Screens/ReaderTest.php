<?php

declare(strict_types=1);

use Halogen\Assistant\OfferedWidget;
use Halogen\Screens\ScreenSchema;
use Halogen\Screens\ScreenTool;
use Halogen\Testing\Reply;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\Fixtures\Wire\SectionFigures;
use Halogen\Tests\Fixtures\Wire\SectionFilters;
use Halogen\Tests\ScreenTestCase;
use Halogen\Tests\WireTestCase;
use Halogen\Widgets\NoFilters;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\travelTo;

uses(ScreenTestCase::class);

final class SealedIssuePolicy
{
    public function viewAny(): bool
    {
        return true;
    }

    public function view(Editor $user, Issue $issue): bool
    {
        return $issue->title !== 'Sealed';
    }
}

final class ClosedPolicy
{
    public function viewAny(): bool
    {
        return false;
    }
}

/**
 * @param  array<string, mixed>  ...$parts
 * @return array<string, mixed>
 */
function screenOf(array ...$parts): array
{
    return ['title' => 'This week', 'parts' => $parts];
}

function printedDesk(): Desk
{
    travelTo('2026-06-15 12:00:00');
    $desk = new Desk;
    foreach ([[10, true, 'published', '2026-06-15'], [20, false, 'published', '2026-06-14'], [30, true, 'draft', '2026-05-20'], [5, false, 'draft', null]] as $at => [$position, $featured, $status, $printed]) {
        Article::query()->create(['issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id, 'title' => "Story {$at}", 'position' => $position, 'featured' => $featured, 'status' => $status, 'printed_at' => $printed]);
    }

    return $desk;
}

it('shows the model the figures that the user sees, over what they may read', function () {
    /** @var ScreenTestCase $this */
    $desk = printedDesk();
    actingAs($desk->ada);
    $screen = screenOf(
        ['type' => 'stats', 'stats' => [
            ['label' => 'All', 'resource' => 'articles', 'aggregate' => 'count'],
            ['label' => 'Printed', 'resource' => 'articles', 'aggregate' => 'count', 'date' => 'printed_at', 'days' => 7],
            ['label' => 'Places', 'resource' => 'articles', 'aggregate' => 'sum', 'column' => 'position'],
            ['label' => 'Mean', 'resource' => 'articles', 'aggregate' => 'avg', 'column' => 'position', 'search' => 'Story'],
        ]],
        ['type' => 'chart', 'chart' => 'bar', 'resource' => 'articles', 'aggregate' => 'count', 'by' => 'status'],
        ['type' => 'chart', 'chart' => 'line', 'resource' => 'articles', 'aggregate' => 'sum', 'column' => 'position', 'date' => 'printed_at', 'interval' => 'day', 'last' => 2],
        ['type' => 'chart', 'chart' => 'pie', 'resource' => 'articles', 'aggregate' => 'count', 'by' => 'featured'],
        ['type' => 'table', 'resource' => 'articles', 'search' => 'Story', 'sort' => '-title', 'columns' => ['title'], 'heading' => 'Stories'],
        ['type' => 'record', 'resource' => 'articles', 'key' => $desk->article->id],
        ['type' => 'widget', 'widget' => 'section-figures', 'filters' => ['section' => 'news']],
        ['type' => 'text', 'text' => 'Read **on**.', 'width' => 'half'],
    );
    $this->fakeAssistant(Reply::call('show-screen', $screen), Reply::text('Shown.'));
    $panel = $this->panel('aide', $desk->forge);
    $chat = $panel->assistant();
    $answer = $chat->send('Show me')->assertToolCalled('show-screen');
    $view = Arr::array($answer->called('tool-output-available', 'show-screen')[0], 'output.screen');
    $url = Arr::string($view, 'url');

    expect($url)->toBe("/aide/forge/assistant/conversations/{$chat->conversation()}/calls/call-1-0/screen")
        ->and(array_column(Arr::array($view, 'parts'), 'type'))->toBe(['stats', 'chart', 'chart', 'chart', 'table', 'record', 'widget', 'text'])
        ->and(data_get($view, 'parts.6.heading'))->toBe('By section')
        ->and(data_get($view, 'parts.4.listUrl'))->toBe('/aide/forge/articles?search=Story&sort=-title')
        ->and(data_get($view, 'parts.7'))->toBe(['type' => 'text', 'text' => 'Read **on**.', 'width' => 'half']);
    $read = $chat->request('GET', "/{$chat->conversation()}/calls/call-1-0")->assertOk();
    $figures = fn (int $part): array => Arr::array((array) $read->json(), "result.parts.{$part}.figures");
    expect(array_map(fn (int $at): array => array_column($figures($at), 'value', 'label'), range(0, 6)))->toBe([
        ['All' => 5, 'Printed' => 2, 'Places' => 65, 'Mean' => 16.25],
        ['Draft' => 3, 'In review' => 0, 'Published' => 2],
        ['2026-06-14' => 20, '2026-06-15' => 10],
        ['Yes' => 2, 'No' => 3],
        ['articles' => 4],
        [], [],
    ]);

    $stats = getJson("{$url}/0")->assertOk()->assertJsonPath('type', 'stats')->assertHeader('Cache-Control', 'no-store, private');
    expect($stats->json('stats.stats.1.comparison'))->toBe(['change' => null, 'days' => 7]);
    getJson("{$url}/1")->assertJsonPath('chart.datasets.0.data', [3, 0, 2]);
    getJson("{$url}/4?page=1&search=Story+2")->assertJsonPath('table.records.data.0.title', 'Story 2')->assertJsonPath('table.records.total', 1)
        ->assertJsonCount(1, 'table.resource.table.columns')->assertJsonMissingPath('table.records.data.0.position');
    getJson("{$url}/5")->assertJsonPath('record.record.title', 'Borrowing');
    getJson("{$url}/6")->assertJsonPath('data.stats.0.value', 5);
    getJson("{$url}/7")->assertNotFound();
    getJson("{$url}/99")->assertNotFound();
});

it('refuses a part at the path of what it names', function (array $part, string $path, string $message) {
    /** @var ScreenTestCase $this */
    $desk = printedDesk();
    /** @var array<string, mixed> $part */
    $this->panel('aide', $desk->forge)->resolveScreen($desk->ada, screenOf(['type' => 'text', 'text' => 'Hi.'], $part))->assertFault("parts[1]{$path}", $message);
})->with(function (): array {
    $chart = ['type' => 'chart', 'chart' => 'bar', 'resource' => 'articles', 'aggregate' => 'count'];
    $table = ['type' => 'table', 'resource' => 'articles'];
    $stat = fn (array $of): array => ['type' => 'stats', 'stats' => [['label' => 'One', 'resource' => 'articles', 'aggregate' => 'count', ...$of]]];

    return [
        'an unknown type' => [['type' => 'html'], '.type', 'A part is a table, stats, a chart, a record, a widget or a text.'],
        'an unknown member' => [[...$table, 'data' => [1]], '.data', 'No such part of a screen.'],
        'a resource that is no one\'s' => [[...$table, 'resource' => 'nope'], '.resource', 'No resource `nope` is open to you: describe-resources lists those that are.'],
        'a resource that is closed to the assistant' => [[...$table, 'resource' => 'tags'], '.resource', 'No resource `tags` is open to you: describe-resources lists those that are.'],
        'a column of no list' => [[...$table, 'columns' => ['title', 'section']], '.columns[1]', 'These records have no column `section` that you may read. The columns are `title`, `author__name`, `issue__title`, `status`, `featured`, `position`, `printed_at`.'],
        'a withheld column' => [[...$table, 'columns' => ['created_at']], '.columns[0]', 'These records have no column `created_at` that you may read. The columns are `title`, `author__name`, `issue__title`, `status`, `featured`, `position`, `printed_at`.'],
        'a filter of no list' => [[...$table, 'filters' => ['nope' => '1']], '.filters.nope', '`nope` isn\'t a filter of these records. The filters are `section`.'],
        'a withheld date' => [$stat(['date' => 'created_at']), '.stats[0].date', 'These records have no column `created_at` that you may read. The columns are `title`, `status`, `featured`, `position`, `printed_at`.'],
        'days of no date' => [$stat(['days' => 7]), '.stats[0].days', '`days` compares the days of a `date`: name the date column.'],
        'too many days' => [$stat(['date' => 'printed_at', 'days' => 400]), '.stats[0].days', 'At most 366.'],
        'a sum of no column' => [$stat(['aggregate' => 'sum']), '.stats[0].column', '`sum` takes a number column.'],
        'a sum of a text' => [$stat(['aggregate' => 'sum', 'column' => 'title']), '.stats[0].column', '`title` isn\'t a number column, which `sum` takes.'],
        'a count of a column' => [$stat(['column' => 'position']), '.stats[0].column', '`count` counts the records, and takes no column.'],
        'a chart over nothing' => [$chart, '', 'A chart needs a `date` to bucket the records by, or a column to group them `by`.'],
        'a chart over both' => [[...$chart, 'date' => 'printed_at', 'by' => 'status'], '', 'A chart is over a `date` or `by` a column, not both.'],
        'a date without an interval' => [[...$chart, 'date' => 'printed_at', 'last' => 3], '.interval', 'A chart over a date takes an `interval`: day, week, month or year.'],
        'a date without buckets' => [[...$chart, 'date' => 'printed_at', 'interval' => 'day'], '.last', 'A chart over a date takes `last`: how many buckets it covers, up to today\'s.'],
        'a date that is a text' => [[...$chart, 'date' => 'title', 'interval' => 'day', 'last' => 3], '.date', '`title` isn\'t a date column.'],
        'a group of texts' => [[...$chart, 'by' => 'title'], '.by', '`title` has neither options nor `true` and `false`, and relates no record.'],
        'another tenant\'s record' => [['type' => 'record', 'resource' => 'articles', 'key' => 2], '.key', 'No such record, or none that you may read.'],
        'a widget that nobody offers' => [['type' => 'widget', 'widget' => 'article-figures'], '.widget', 'No widget `article-figures` is open to you.'],
    ];
});

it('says all that keeps a screen from its viewer', function () {
    /** @var ScreenTestCase $this */
    $desk = printedDesk();
    $panel = $this->panel('aide', $desk->forge);
    $text = ['type' => 'text', 'text' => 'Hi.'];
    $panel->resolveScreen($desk->ada, screenOf(...array_fill(0, 13, $text)))->assertFault('parts', 'At most 12 items.');
    $panel->resolveScreen($desk->ada, ['title' => str_repeat('a', 121), 'parts' => []])->assertFault('title', 'At most 120 characters.')->assertFault('parts', 'At least 1 item.');
    expect($panel->resolveScreen($desk->ada, screenOf($text, ['type' => 'table', 'resource' => 'nope'], ['type' => 'table', 'resource' => 'articles', 'columns' => ['nope'], 'width' => 'half']))->faults)->toHaveCount(2);
    $panel->resolveScreen($desk->ada, screenOf(['type' => 'widget', 'widget' => 'section-figures']))->assertFault('parts[0].filters.section', 'This value is required.');
    $panel->resolveScreen(WireTestCase::editor('intern', $desk->forge), screenOf(['type' => 'widget', 'widget' => 'section-figures', 'filters' => ['section' => 'news']]))->assertFault('parts[0].widget', 'No widget `section-figures` is open to you.');

    actingAs($desk->ada);
    $this->fakeAssistant(Reply::call('show-screen', screenOf(['type' => 'table', 'resource' => 'nope'])), Reply::text('No.'));
    $panel->assistant()->send('Show me')->assertToolError('show-screen', 'The screen isn\'t valid. parts[0].resource: No resource `nope` is open to you: describe-resources lists those that are.');
});

it('groups by the records that the viewer may read, and names no other', function () {
    /** @var ScreenTestCase $this */
    $desk = printedDesk();
    Gate::policy(Issue::class, SealedIssuePolicy::class);
    $sealed = Issue::query()->create(['publication_id' => $desk->forge->id, 'title' => 'Sealed']);
    Article::query()->create(['issue_id' => $sealed->id, 'author_id' => $desk->ada->id, 'title' => 'Hidden issue']);
    actingAs($desk->ada);
    $chart = ['type' => 'chart', 'chart' => 'pie', 'resource' => 'articles', 'aggregate' => 'count'];
    $this->fakeAssistant(Reply::call('show-screen', screenOf([...$chart, 'by' => 'issue'], [...$chart, 'by' => 'issue_id'])), Reply::text('Shown.'));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $chat->send('Show me')->assertToolCalled('show-screen');
    foreach ([0, 1] as $part) {
        getJson("/aide/forge/assistant/conversations/{$chat->conversation()}/calls/call-1-0/screen/{$part}")->assertJsonPath('chart.labels', ['June', 'Other'])->assertJsonPath('chart.datasets.0.data', [5, 1]);
    }
    $panel = $this->panel('aide', $desk->forge);
    $panel->resolveScreen($desk->ada, screenOf([...$chart, 'by' => 'author_id']))->assertResolved();
    Gate::policy(Editor::class, ClosedPolicy::class);
    $panel->resolveScreen($desk->ada, screenOf([...$chart, 'by' => 'author_id']))->assertFault('parts[0].by', 'This action is unauthorized.');
});

it('reads a screen as its viewer each time, and computes a part once its data is asked for', function () {
    /** @var ScreenTestCase $this */
    $desk = printedDesk();
    actingAs($desk->ada);
    $this->fakeAssistant(Reply::call('show-screen', screenOf(['type' => 'stats', 'stats' => [['label' => 'All', 'resource' => 'articles', 'aggregate' => 'count']]], ['type' => 'record', 'resource' => 'articles', 'key' => $desk->article->id])), Reply::text('Shown.'), Reply::text('Yes.'), Reply::text('Yes.'));
    $chat = $this->panel('aide', $desk->forge)->assistant();
    $chat->send('Show me');
    $url = "/aide/forge/assistant/conversations/{$chat->conversation()}/calls/call-1-0/screen";
    $chat->send('And?');
    $chat->send('And then?');

    $counts = 0;
    DB::listen(function ($query) use (&$counts): void {
        $counts += str_contains($query->sql, 'count(') && str_contains($query->sql, '"articles"') ? 1 : 0;
    });
    get($url)->assertOk();
    expect($counts)->toBe(0);
    getJson("{$url}/0")->assertJsonPath('stats.stats.0.value', 5);
    $desk->article->delete();
    getJson("{$url}/0")->assertJsonPath('stats.stats.0.value', 4);
    getJson("{$url}/1")->assertNotFound();
    $page = $this->panel('aide', $desk->forge)->get("assistant/conversations/{$chat->conversation()}/calls/call-1-0/screen");
    expect($page->prop('view.parts.1'))->toBe(['type' => 'notice', 'text' => 'You don\'t have access to this part'])
        ->and($page->prop('source'))->toBe(['conversationId' => $chat->conversation(), 'toolCallId' => 'call-1-0']);

    Session::flush();
    actingAs(WireTestCase::editor('editor', $desk->forge));
    getJson("{$url}/0")->assertNotFound();
    get($url)->assertNotFound();
});

it('gives the model the screen\'s tool of every implementation, with the widgets that the user sees', function () {
    foreach (assistantCases('show-screen') as $case) {
        $offered = $case->widgets === [] ? [] : [new OfferedWidget(SectionFigures::make(), NoFilters::class)];
        $input = json_encode(ScreenSchema::input($offered), JSON_THROW_ON_ERROR);

        expect(ScreenTool::DESCRIPTION)->toBe($case->tool->description)
            ->and(json_decode(str_replace('section-figures', $case->widgets[0] ?? '', $input)))->toEqual($case->tool->parameters);
    }
});

it('tells the model what each widget\'s filters take', function () {
    expect(data_get(ScreenSchema::input([new OfferedWidget(SectionFigures::make(), SectionFilters::class)]), 'properties.parts.items.properties.widget.description'))->toContain('`section-figures` takes {');
});
