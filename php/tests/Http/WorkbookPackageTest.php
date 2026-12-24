<?php

declare(strict_types=1);

use Halogen\Export\Csv;
use Halogen\InvalidDeclarations;
use Halogen\PanelChecks;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Support\OpenSpout;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Storage;

uses(DepotTestCase::class);

/** @return list<string> What the depot's panel refuses to boot with. */
function refusedAtBoot(): array
{
    $panel = app(Panels::class)->get('depot');
    try {
        app(PanelChecks::class)->run($panel, PanelResources::build($panel, app()));
    } catch (InvalidDeclarations $invalid) {
        return array_values(array_filter($invalid->problems, fn (string $problem): bool => str_contains($problem, 'workbook')));
    }

    return [];
}

it('takes the first release that bounds a workbook, and those after it', function (?string $version, ?string $problem) {
    expect((new OpenSpout($version))->problem())->toBe($problem);
})->with([
    'the first' => ['5.16.1.0', null],
    'a later one' => ['5.16.2.0', null],
    'the next major' => ['6.0.0.0', null],
    'the branch of 5' => ['5.9999999.9999999.9999999-dev', null],
    'the last before' => ['5.16.0.0', 'an Excel workbook needs openspout/openspout 5.16.1 or later, and [5.16.0.0] is installed. CSV works with any.'],
    'the last 4' => ['4.33.0.0', 'an Excel workbook needs openspout/openspout 5.16.1 or later, and [4.33.0.0] is installed. CSV works with any.'],
    'one without a number' => ['unknown', 'an Excel workbook needs openspout/openspout 5.16.1 or later, and [unknown] is installed. CSV works with any.'],
    'none' => [null, 'an Excel workbook needs OpenSpout: run `composer require openspout/openspout`.'],
]);

it('reads the installed release', function () {
    expect(app(OpenSpout::class)->version)->toStartWith('5.')->and(app(OpenSpout::class)->problem())->toBeNull();
});

it('writes and reads no workbook with an older release', function () {
    [$publication, $editor] = depot();
    order($publication, 'F-1');
    $book = workbook([['Reference', 'Email'], ['F-2', 'a@example.com']]);
    app()->instance(OpenSpout::class, new OpenSpout('4.33.0.0'));

    import($book, name: 'orders.xlsx')->assertSessionHasErrors(['file' => "The file isn't a CSV file or an Excel workbook that can be read."]);
    expect(Order::query()->pluck('reference')->all())->toBe(['F-1']);
    export(['format' => 'xlsx']);
    expect(told($editor))->toMatchArray(['title' => 'Export failed', 'status' => 'danger'])->and(Storage::disk('local')->allFiles())->toBe([]);

    import("Reference,Email\nF-2,a@example.com\n")->assertSessionHasNoErrors();
    expect(Order::query()->orderBy('reference')->pluck('reference')->all())->toBe(['F-1', 'F-2']);
});

it('refuses to boot an export that offers a workbook with an older release', function () {
    expect(refusedAtBoot())->toBe([]);
    app()->instance(OpenSpout::class, new OpenSpout('4.33.0.0'));

    expect(refusedAtBoot())->toBe([
        OrderResource::class.'::export(): an Excel workbook needs openspout/openspout 5.16.1 or later, and [4.33.0.0] is installed. CSV works with any.',
    ]);

    OrderResource::$formats = [new Csv];
    expect(refusedAtBoot())->toBe([]);
});

it('has the doctor tell why an import refuses a workbook', function (?string $version, bool $isTold) {
    app()->instance(OpenSpout::class, new OpenSpout($version));
    Artisan::call('halogen:doctor', ['--json' => true]);

    expect(str_contains(Artisan::output(), "The panel's imports refuse a workbook: an Excel workbook needs openspout"))->toBe($isTold);
})->with([['4.33.0.0', true], ['5.16.1.0', false], [null, false]]);
