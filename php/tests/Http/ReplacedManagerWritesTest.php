<?php

declare(strict_types=1);

use Halogen\Action\CreateAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueSeries;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Context;
use Illuminate\Support\Facades\DB;

uses(NewsroomTestCase::class);

/** An issue whose manager writes its series, and leaves the delete to the resource. */
function serialized(bool $hasButtons): Issue
{
    [$issue] = twoIssues();
    app()->bind(IssueSeries::class, fn () => new /** @extends RelationManager<Issue, Series> */ class($hasButtons) extends RelationManager
    {
        public function __construct(private readonly bool $hasButtons) {}

        public function relationship(Columns $issue): Relation
        {
            return $issue->series;
        }

        public function form(Columns $series): Form
        {
            return Form::make([TextInput::make($series->title)->required(), TextInput::make($series->input('note'))]);
        }

        public function headerActions(Columns $series): array
        {
            return [$this->hasButtons ? CreateAction::make()->createUsing(fn (Series $one, array $inputs): Series => $this->write($one, 'created by the button', $inputs)) : CreateAction::make()];
        }

        public function table(Columns $series): Table
        {
            return Table::make([TextColumn::make($series->title)])->recordActions($this->hasButtons
                ? [EditAction::make()->saveUsing(fn (Series $one, array $inputs): Series => $this->write($one, 'saved by the button', $inputs)), DeleteAction::make()->deleteUsing(fn (Series $one): bool => $one->update(['title' => 'Emptied by the button']))]
                : [EditAction::make(), DeleteAction::make()]);
        }

        public function createRecord(Model $series, array $inputs): Model
        {
            return $this->write($series, 'created by the manager', $inputs);
        }

        public function saveRecord(Model $series, array $inputs): void
        {
            $this->write($series, 'saved by the manager', $inputs);
        }

        public function createdNotification(Model $series, Notification $notification): Notification
        {
            return Notification::make("{$series->title} runs in the issue");
        }

        public function savedNotification(Model $series, Notification $notification): ?Notification
        {
            return null;
        }

        /** @param  array<string, mixed>  $inputs */
        private function write(Series $series, string $by, array $inputs): Series
        {
            Context::push('written', $inputs);
            $series->fill(['title' => "{$series->title}, {$by}"])->saveOrFail();

            return $series;
        }
    });
    app()->instance(SeriesResource::class, new class extends SeriesResource
    {
        public function deleteRecord(Model $series): bool
        {
            return $series->update(['title' => 'Emptied by the resource']);
        }

        // The manager's own save doesn't come here.
        public function saveRecord(Model $series, array $inputs): void
        {
            throw new LogicException('Not this one.');
        }
    });

    return $issue;
}

it('writes through the manager, or through one button in its place', function (bool $hasButtons, string $by) {
    $issue = serialized($hasButtons);
    $path = "issues/{$issue->id}/relations/series";

    relate($path, ['title' => 'Crabs'])->assertSessionHas('inertia.flash_data.toasts.0.title', "Crabs, created by the {$by} runs in the issue");
    $series = $issue->series()->sole();
    session()->forget('inertia.flash_data');
    relate("{$path}/{$series->id}", ['title' => 'Gophers'], 'patch')->assertSessionHasNoErrors()->assertSessionMissing('inertia.flash_data.toasts');
    expect($series->refresh()->title)->toBe("Gophers, saved by the {$by}");
    relate("{$path}/{$series->id}/actions/delete")->assertSessionHasNoErrors();
    expect($series->refresh()->title)->toBe($hasButtons ? 'Emptied by the button' : 'Emptied by the resource');
})->with([[false, 'manager'], [true, 'button']]);

it('hands the form\'s extra input to createUsing(), or to the manager\'s createRecord()', function (bool $hasButtons) {
    $issue = serialized($hasButtons);

    relate("issues/{$issue->id}/relations/series", ['title' => 'Crabs', 'note' => 'Weekly'])->assertSessionHasNoErrors();
    expect(Context::get('written'))->toBe([['note' => 'Weekly']]);
})->with([true, false]);

it('hands the form\'s extra input to saveUsing(), or to the manager\'s saveRecord()', function (bool $hasButtons) {
    $issue = serialized($hasButtons);
    $series = series($issue, 'Crabs');

    relate("issues/{$issue->id}/relations/series/{$series->id}", ['title' => 'Gophers', 'note' => 'Monthly'], 'patch')->assertSessionHasNoErrors();
    expect(Context::get('written'))->toBe([['note' => 'Monthly']]);
})->with([true, false]);

it('keeps the related policy and the owner around the writes of the host\'s', function () {
    $issue = serialized(hasButtons: true);
    $path = "issues/{$issue->id}/relations/series";
    $series = series($issue, 'Crabs');
    DB::table('users')->update(['role' => 'proofreader']);
    auth()->user()?->refresh();

    relate($path, ['title' => 'Gophers'])->assertForbidden();
    relate("{$path}/{$series->id}", ['title' => 'Gophers'], 'patch')->assertForbidden();
    relate("{$path}/{$series->id}/actions/delete")->assertForbidden();
    expect($issue->series()->pluck('title')->all())->toBe(['Crabs']);
});
