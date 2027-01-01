<?php

declare(strict_types=1);

use Halogen\Action\NoInput;
use Halogen\Export\CellText;
use Halogen\Export\ExportColumn;
use Halogen\Export\SheetColumn;
use Halogen\Support\ListCell;

it('writes and reads a list as every language does', function () {
    /** @var array{written: non-empty-list<array{items: list<string>, separator: string, cell: string}>, read: non-empty-list<array{items: list<string>, separator: string, cell: string}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/conformance/vectors/list-cells.json'), true, flags: JSON_THROW_ON_ERROR);

    foreach ($vector['written'] as $case) {
        expect(ListCell::join($case['items'], $case['separator']))->toBe($case['cell']);
    }
    foreach ([...$vector['written'], ...$vector['read']] as $case) {
        expect(ListCell::split($case['cell'], $case['separator']))->toBe($case['items']);
    }
});

it('writes a list of lists as JSON, as every language does', function () {
    /** @var array{nested: non-empty-list<array{list: list<list<string>>, cell: string}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/conformance/vectors/list-cells.json'), true, flags: JSON_THROW_ON_ERROR);
    $column = new SheetColumn(null, ExportColumn::computed('pairs', fn () => null)->label('Pairs'), true);

    foreach ($vector['nested'] as $case) {
        expect(new CellText('UTC', new NoInput)->of($column, $case['list'])->text)->toBe($case['cell']);
    }
});
