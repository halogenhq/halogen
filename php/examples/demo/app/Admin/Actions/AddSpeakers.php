<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Meetup;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;

/** @extends Action<Meetup, AddSpeakersInput> */
final class AddSpeakers extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    /** A click beside the slide-over leaves it open, since a list of speakers is costly to type again. */
    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Add speakers'))
            ->pastLabel(__('Added speakers'))
            ->slideOver()
            ->withoutClosingByClickingAway()
            ->schema(AddSpeakersInput::class, fn (Columns $input): array => [Lineup::field($input)]);
    }

    public function handle(Meetup $meetup, AddSpeakersInput $input): ActionResult
    {
        Lineup::extend($meetup, $input->speakers);

        return ActionResult::success(__('Speakers added'));
    }
}
