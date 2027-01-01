<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityExport;
use Halogen\Tests\PanelTestCase;

uses(PanelTestCase::class);

it('writes each value of a change as the vector has it', function (stdClass $change, string $before, string $after) {
    expect(ActivityExport::ofChange($change))->toBe(['field' => $change->label, 'before' => $before, 'after' => $after]);
})->with(function () {
    /** @var object{cases: non-empty-list<object{change: stdClass, before: string, after: string}>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/conformance/vectors/activity-cells.json'), flags: JSON_THROW_ON_ERROR);
    foreach ($vector->cases as $case) {
        yield [$case->change, $case->before, $case->after];
    }
});
