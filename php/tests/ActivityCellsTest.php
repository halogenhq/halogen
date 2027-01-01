<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityExport;
use Halogen\Tests\PanelTestCase;

uses(PanelTestCase::class);

it('writes each value of a change as the vector has it', function (stdClass $case) {
    expect(ActivityExport::ofChange($case->change))->toBe(['field' => $case->change->label, 'before' => $case->before, 'after' => $case->after]);
})->with(function () {
    /** @var object{cases: non-empty-list<stdClass>} $vector */
    $vector = json_decode((string) file_get_contents(dirname(__DIR__, 2).'/conformance/vectors/activity-cells.json'), flags: JSON_THROW_ON_ERROR);
    foreach ($vector->cases as $at => $case) {
        yield "{$at} {$case->change->field}" => [$case];
    }
});
