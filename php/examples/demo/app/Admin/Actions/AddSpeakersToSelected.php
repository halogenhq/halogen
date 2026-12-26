<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Meetup;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/**
 * Adds a touring speaker's dates. A tour is announced whole, so one full lineup leaves every selected meetup as it is.
 *
 * @extends BulkAction<Meetup, AddSpeakersInput>
 */
final class AddSpeakersToSelected extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Add speakers'))
            ->pastLabel(__('Added speakers'))
            ->icon(Icon::UserPlus)
            ->slideOver()
            ->schema(AddSpeakersInput::class, fn (Columns $input): array => [Lineup::field($input)])
            ->atomic()
            ->failureNotificationTitle(__('Not every meetup got the speakers'));
    }

    public function handle(Meetup $meetup, AddSpeakersInput $input): void
    {
        if (count($meetup->speakers) + count($input->speakers) > Lineup::SIZE) {
            throw new Fail(__(":title's lineup is full", ['title' => $meetup->title]));
        }
        Lineup::extend($meetup, $input->speakers);
    }
}
