<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Festival\Speaker;

it('refuses a list whose numbers of items contradict each other', function () {
    $speakers = fn (): Repeater => Repeater::make((new Columns(Festival::class))->speakers, Speaker::class, fn (Columns $speaker): array => [
        TextInput::make($speaker->name),
    ]);

    expect($speakers()->minItems(1)->maxItems(2)->defaultItems(2)->problems())->toBe([])
        ->and($speakers()->minItems(3)->maxItems(2)->problems())->toBe(['takes fewer items at most than its minItems().'])
        ->and($speakers()->maxItems(2)->defaultItems(3)->problems())->toBe(['starts with more items than its maxItems() takes.']);
});
