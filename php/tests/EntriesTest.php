<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\ValueKind;
use Halogen\Entries\Entry;
use Halogen\Entries\IconEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Radio;
use Halogen\Form\Select;
use Halogen\Form\ShownForm;
use Halogen\Form\ToggleButtons;
use Halogen\Schema\Absent;
use Halogen\Schema\Icon;
use Halogen\Table\Board;
use Halogen\Table\Count;
use Halogen\Table\IconColumn;
use Halogen\Table\Sum;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Models\Meetup;
use Halogen\Tests\TestCase;

uses(TestCase::class);

it('keeps the currency, the locale and the decimal places of an amount in any order', function () {
    $format = fn (TextColumn $column): mixed => json_decode((string) json_encode($column->toSchema(Absent::Property)), associative: true);
    $title = (new Columns(Festival::class))->title;

    expect($format(TextColumn::make($title)->money('USD')->numeric(0)))->toMatchArray(['numeric' => ['currency' => 'USD', 'decimalPlaces' => 0]])
        ->and($format(TextColumn::make($title)->numeric(0)->money('USD')))->toMatchArray(['numeric' => ['currency' => 'USD', 'decimalPlaces' => 0]])
        ->and($format(TextColumn::make($title)->locale('de-DE')->numeric(1)->money('EUR')))->toMatchArray(['numeric' => ['currency' => 'EUR', 'decimalPlaces' => 1, 'locale' => 'de-DE']])
        ->and($format(TextColumn::make($title)->locale('de_DE')->money('EUR')))->toMatchArray(['numeric' => ['currency' => 'EUR', 'locale' => 'de-DE']])
        ->and(fn () => TextColumn::make($title)->locale('en_US_US'))->toThrow(InvalidArgumentException::class, "[en_US_US] isn't a language tag");
});

it('shows an amount in the currency that its record gives, and adds up none', function () {
    $title = (new Columns(Festival::class))->title;
    $column = fn (string|BackedEnum|null $code): TextColumn => TextColumn::make($title)->moneyUsing(fn (Festival $festival): string|BackedEnum|null => $code);

    expect($column('jpy')->cell(new Festival)?->currency)->toBe('JPY')
        ->and(TextEntry::make($title)->moneyUsing(fn (): string => 'vnd')->currencyOf(new Festival))->toBe('VND')
        ->and($column('')->cell(new Festival))->toBeNull()
        ->and($column('euros')->cell(new Festival))->toBeNull()
        ->and($column(null)->cell(new Festival))->toBeNull()
        ->and($column('JPY')->summarize(Count::make())->problems())->toBe([])
        ->and($column('JPY')->summarize(Sum::make())->problems())->toHaveCount(1);
});

it('shows an icon for each item of a list', function () {
    $festival = new Columns(Festival::class);

    expect(IconEntry::make($festival->speakers)->accepts())->toContain(ValueKind::Json)
        ->and(IconEntry::boolean($festival->speakers)->accepts())->toBe([ValueKind::Boolean]); // @phpstan-ignore argument.type
});

it('takes the labels, the colors and the icons of an enum', function (TextColumn|TextEntry|IconColumn|IconEntry $shown) {
    $schema = $shown instanceof Entry ? $shown->toSchema(new ShownForm([], fn (): bool => true)) : $shown->toSchema(Absent::Property);

    expect($shown->problems())->toBe([])
        ->and(json_decode((string) json_encode($schema), associative: true))->toMatchArray([
            'labels' => [['value' => 'in-person', 'label' => 'At a venue'], ['value' => 'online', 'label' => 'By video']],
            'colors' => [['value' => 'in-person', 'color' => 'success'], ['value' => 'online', 'color' => 'info']],
            'icons' => [['value' => 'in-person', 'icon' => 'map-pin'], ['value' => 'online', 'icon' => 'video']],
        ]);
})->with([
    'text column' => fn () => TextColumn::enum((new Columns(Meetup::class))->format)->labels(['online' => 'By video']),
    'text entry' => fn () => TextEntry::enum((new Columns(Meetup::class))->format)->labels(['online' => 'By video']),
    'icon column' => fn () => IconColumn::enum((new Columns(Meetup::class))->format)->labels(['online' => 'By video']),
    'icon entry' => fn () => IconEntry::enum((new Columns(Meetup::class))->format)->labels(['online' => 'By video']),
]);

it('leaves out the icons of an enum, and keeps its own', function (TextColumn|TextEntry|Board|Select|ToggleButtons|Radio $shown) {
    $icons = function (TextColumn|TextEntry|Board|Select|ToggleButtons|Radio $shown): int {
        $schema = match (true) {
            $shown instanceof Board => $shown->toSchema(),
            $shown instanceof TextColumn => $shown->toSchema(Absent::Property),
            default => $shown->toSchema(new ShownForm([], fn (): bool => true)),
        };

        return (int) preg_match_all('/"(map-pin|video)"/', (string) json_encode($schema));
    };

    expect($icons(clone $shown))->toBe(2)
        ->and($icons((clone $shown)->withoutIcons()))->toBe(0)
        ->and($icons((clone $shown)->withoutIcons()->icons(['online' => Icon::Video])))->toBe(1);
})->with([
    'text column' => fn () => TextColumn::enum((new Columns(Meetup::class))->format)->badge(),
    'text entry' => fn () => TextEntry::enum((new Columns(Meetup::class))->format)->badge(),
    'board' => fn () => Board::enum((new Columns(Meetup::class))->format),
    'select' => fn () => Select::enum((new Columns(Meetup::class))->format),
    'toggle buttons' => fn () => ToggleButtons::enum((new Columns(Meetup::class))->format),
    'radio cards' => fn () => Radio::enum((new Columns(Meetup::class))->format)->cards(),
]);

it('takes the labels of the enum that a list holds, by its cases\' names', function () {
    $levels = (new Columns(Meetup::class))->levels;

    $column = (array) json_decode((string) json_encode(TextColumn::enum($levels)->badge()->toSchema(Absent::Property)), associative: true);

    expect($column['labels'] ?? null)->toBe([['label' => 'First timer', 'value' => 1], ['label' => 'Regular', 'value' => 2]])
        ->and(array_intersect_key($column, ['colors' => true, 'icons' => true]))->toBe([])
        ->and(IconColumn::enum($levels)->problems())->toBe(['shows an enum whose cases have no icon: implement Halogen\HasIcon on it, or call icons().'])
        ->and(IconEntry::enum($levels)->problems())->toBe(['shows an enum whose cases have no icon: implement Halogen\HasIcon on it, or call icons().'])
        ->and(IconEntry::enum($levels)->iconUsing(fn (): Icon => Icon::Sprout)->problems())->toBe([])
        ->and(IconEntry::enum($levels)->icons([1 => Icon::Sprout])->problems())->toBe([]);
});

it('refuses the enum of a column that the model casts to none', function (TextColumn|TextEntry|IconColumn|IconEntry $shown) {
    expect($shown->problems())->toContain('needs a column that the model casts to a backed enum.');
})->with([
    'text column' => fn () => TextColumn::enum((new Columns(Meetup::class))->seats), // @phpstan-ignore argument.type
    'text entry' => fn () => TextEntry::enum((new Columns(Meetup::class))->seats), // @phpstan-ignore argument.type
    'icon column' => fn () => IconColumn::enum((new Columns(Meetup::class))->seats), // @phpstan-ignore argument.type
    'icon entry' => fn () => IconEntry::enum((new Columns(Meetup::class))->seats), // @phpstan-ignore argument.type
]);
