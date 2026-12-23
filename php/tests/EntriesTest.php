<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\ValueKind;
use Halogen\Entries\IconEntry;
use Halogen\Schema\Absent;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\TestCase;

uses(TestCase::class);

it('keeps the currency, the locale and the decimal places of an amount in any order', function () {
    $format = fn (TextColumn $column): mixed => json_decode((string) json_encode($column->toSchema(Absent::Property)), associative: true);
    $title = (new Columns(Festival::class))->title;

    expect($format(TextColumn::make($title)->money('USD')->numeric(0)))->toMatchArray(['numeric' => ['currency' => 'USD', 'decimalPlaces' => 0]])
        ->and($format(TextColumn::make($title)->numeric(0)->money('USD')))->toMatchArray(['numeric' => ['currency' => 'USD', 'decimalPlaces' => 0]])
        ->and($format(TextColumn::make($title)->locale('de-DE')->numeric(1)->money('EUR')))->toMatchArray(['numeric' => ['currency' => 'EUR', 'decimalPlaces' => 1, 'locale' => 'de-DE']])
        ->and(fn () => TextColumn::make($title)->locale('de_DE'))->toThrow(InvalidArgumentException::class, "[de_DE] isn't a language tag");
});

it('shows an icon for each item of a list', function () {
    $festival = new Columns(Festival::class);

    expect(IconEntry::make($festival->speakers)->accepts())->toContain(ValueKind::Json)
        ->and(IconEntry::boolean($festival->speakers)->accepts())->toBe([ValueKind::Boolean]); // @phpstan-ignore argument.type
});
