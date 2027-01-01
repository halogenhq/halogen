<?php

declare(strict_types=1);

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
