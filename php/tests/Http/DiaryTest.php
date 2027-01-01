<?php

declare(strict_types=1);

use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Halogen\Tests\Fixtures\Diary\CountedResource;
use Halogen\Tests\Fixtures\Diary\DiaryPanelProvider;
use Halogen\Tests\Fixtures\Diary\UncheckedResource;
use Halogen\Tests\Fixtures\Workshop\Stage;
use Halogen\Tests\ProgrammeTestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;
use function Pest\Laravel\withToken;

uses(ProgrammeTestCase::class);

beforeEach(function () {
    app()->register(DiaryPanelProvider::class);
    actingAs(user('admin'));
});

/** @return array<string, mixed> The props of a page of the diary, which hold the contract. */
function diary(string $url, string $definition): array
{
    return wire(propsOf(get("/diary/{$url}"), $definition));
}

/** @return array<string, mixed> What a calendar of the diary's dashboard shows. */
function appointments(string $widget, string $query = ''): array
{
    /** @var array<string, mixed> */
    return get("/diary/diary?{$query}", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('diary'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => "widget:{$widget}"])->assertOk()->json("props.widget:{$widget}");
}

describe('a resource without the version check', function () {
    it('sends no version, and lets the last save win', function () {
        $repair = repair(['title' => 'Kettle', 'minutes' => 5]);
        $list = diary('repairs', 'ResourcesIndexProps');

        expect(diary("repairs/{$repair->id}/edit", 'ResourcesEditProps')['record'])->not->toHaveKey('$version')
            ->and($list['recordVersions'] ?? null)->toBeNull()
            ->and(data_get($list, "recordActions.{$repair->id}.finish.version"))->toBeNull();

        patch("/diary/repairs/{$repair->id}", ['title' => 'Radio', 'minutes' => 9], ['If-Match' => etag($repair, 'older')])->assertSessionHasNoErrors()->assertInertiaFlashMissing('conflict');
        patchJson("/diary/repairs/{$repair->id}/columns/title", ['value' => 'Clock'], ['If-Match' => etag($repair, 'older')])->assertInertiaFlashMissing('conflict');
        expect($repair->refresh()->only('title', 'minutes'))->toBe(['title' => 'Clock', 'minutes' => 9]);
    });

    it('runs an action that asks for a version on whatever the record holds', function () {
        [$repair, $other] = [repair(), repair()];

        postJson("/diary/repairs/{$repair->id}/actions/finish", [], ['If-Match' => etag($repair, 'older')])->assertRedirect();
        postJson('/diary/repairs/bulk-actions/finish-selected', ['keys' => [(string) $other->id], 'versions' => [$other->id => etag($other, 'older')]])->assertRedirect();
        expect([$repair->refresh()->stage, $other->refresh()->stage])->toBe([Stage::Done, Stage::Done]);
    });

    it('asks a program for no version', function () {
        $repair = repair();
        withToken(app(AccessTokens::class)->create('diary', user('editor', 'script@example.com'), 'Script', Grant::make(AiScope::Read, AiScope::Write, AiScope::Actions))->plainText);

        getJson("/diary/api/repairs/{$repair->id}")->assertOk()->assertHeaderMissing('ETag');
        patchJson("/diary/api/repairs/{$repair->id}", ['title' => 'Radio'], ['If-Match' => '"older"'])->assertOk()->assertHeaderMissing('ETag');
        postJson('/diary/api/repairs/actions/finish', ['selection' => ['keys' => [(string) $repair->id]]])->assertOk();
        expect($repair->refresh()->only('title', 'stage'))->toBe(['title' => 'Radio', 'stage' => Stage::Done])
            ->and(json_encode(getJson('/diary/api/openapi.json')->assertOk()->json('paths')))->not->toContain('If-Match');
    });
});

it("refuses a field that writes the count of the saves, and a count that the check doesn't read", function () {
    expect(faults([new CountedResource]))->toContain('CountedResource::form(): a field writes [position], which counts the saves for the version check.')
        ->and(faults([new UncheckedResource]))->toContain("::version(): [position] counts the saves, which hasVersionCheck() doesn't check.")
        ->and(str_contains(faults([new UncheckedResource]), 'a field writes'))->toBeFalse();
});

it('shows the headings of the resource, on each page and for each record', function () {
    [$paid, $open] = [repair(['paid' => true]), repair()];

    expect(diary('repairs', 'ResourcesIndexProps')['heading'])->toBe(['subheading' => 'Repairs start at nine.'])
        ->and(diary('repairs/create', 'ResourcesCreateProps')['heading'])->toEqual(['title' => 'Book a repair', 'breadcrumb' => 'Book'])
        ->and(diary("repairs/{$paid->id}/edit", 'ResourcesEditProps')['heading'])->toEqual(['heading' => 'Kettle, paid', 'subheading' => 'The customer has the receipt.'])
        ->and(diary("repairs/{$open->id}/edit", 'ResourcesEditProps'))->not->toHaveKey('heading')
        ->and(diary("repairs/{$paid->id}", 'ResourcesViewProps'))->not->toHaveKey('heading');
});

describe('a calendar on a dashboard', function () {
    beforeEach(function () {
        foreach (['Radio' => 10, 'Clock' => 11, 'Private' => 10] as $title => $day) {
            repair(['title' => $title, 'paid' => true, 'due_at' => "2031-03-{$day} 12:00:00"]);
        }
        repair(['title' => 'Unpaid', 'due_at' => '2031-03-10 12:00:00']);
    });

    it('shows the records of the day that the page asks for', function () {
        $day = appointments('appointments', 'appointments[date]=2031-03-10');
        $month = appointments('repair-month', 'repair-month[date]=2031-03-01&appointments[date]=2031-03-10');

        expect(data_get($day, 'records.data.*.title'))->toBe(['Radio'])
            ->and($day['query'])->toMatchArray(['layout' => 'calendar', 'calendar' => 'day', 'date' => '2031-03-10'])
            ->and(data_get($day, 'resource.table.calendar'))->toBe(['start' => 'due_at', 'withoutMoves' => true])
            ->and($month['query'])->toMatchArray(['layout' => 'calendar', 'calendar' => 'month', 'date' => '2031-03-01'])
            ->and(data_get($month, 'records.data.*.title'))->toEqualCanonicalizing(['Radio', 'Clock', 'Private', 'Unpaid'])
            ->and(data_get(appointments('appointments', 'appointments[date]=2031-03-10&appointments[calendar]=week'), 'records.data.*.title'))->toEqualCanonicalizing(['Radio', 'Clock'])
            ->and(data_get(appointments('appointments', 'appointments[calendar]=year'), 'query.calendar'))->toBe('day')
            ->and(data_get(appointments('appointments', 'appointments[layout]=board'), 'query.layout'))->toBe('calendar');
    });

    it('shows the planner beside it, on the view and the date that the page asks for', function () {
        $rota = appointments('repair-rota', 'repair-rota[date]=2031-03-01');

        expect(data_get($rota, 'records.data.*.title'))->toEqualCanonicalizing(['Radio', 'Clock', 'Private'])
            ->and($rota['query'])->toMatchArray(['layout' => 'planner', 'planner' => 'month', 'date' => '2031-03-01'])
            ->and($rota['plannerRows'])->toBe([['value' => null]])
            ->and(data_get($rota, 'resource.table'))->not->toHaveKey('calendar')->toHaveKey('planner')
            ->and(data_get(appointments('repair-rota', 'repair-rota[date]=2031-03-10&repair-rota[planner]=day'), 'records.data.*.title'))->toEqualCanonicalizing(['Radio', 'Private']);
    });

    it('loads as it scrolls into view, across the grid', function () {
        expect(data_get(wire(get('/diary/diary')->assertOk()->inertiaProps('dashboard')), 'widgets.0'))
            ->toMatchArray(['component' => 'CalendarWidget', 'name' => 'appointments', 'columnSpan' => ['default' => 'full'], 'whenVisible' => true]);
    });

    it('is hidden from who may not see the dates', function () {
        actingAs(user('editor', 'editor@example.com'));
        expect(data_get(wire(get('/diary/diary')->assertOk()->inertiaProps('dashboard')), 'widgets'))->toBe([]);
    });
});
