<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Meetup;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/**
 * Adds a touring speaker's dates. A tour is announced whole, so one full lineup leaves every selected meetup as it is.
 *
 * @extends BulkAction<Meetup, AddSpeakersInput>
 */
final class AddSpeakersToSelected extends BulkAction
{
    protected string $model = Meetup::class;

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

    public function handle(Model $record, Input $input): void
    {
        if (count($record->speakers) + count($input->speakers) > Lineup::SIZE) {
            throw new Fail(__(":title's lineup is full", ['title' => $record->title]));
        }
        Lineup::extend($record, $input->speakers);
    }
}
