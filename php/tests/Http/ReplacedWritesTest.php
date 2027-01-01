<?php

declare(strict_types=1);

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordUpdated;
use Halogen\Notification;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\RedirectPage;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Event;

uses(NewsroomTestCase::class);

/**
 * Gives the issues writes of the host's own, which run on rows, in the toolbar and from the edit page.
 *
 * @param  (Closure(Issue): mixed)|null  $save
 * @param  (Closure(Issue): bool)|null  $delete
 * @param  (Closure(Issue): bool)|null  $button
 */
function rewrite(?Closure $save = null, ?Closure $delete = null, ?Closure $button = null): void
{
    // The panel keeps the resource that it built for the first request.
    $resource = app()->bound(IssueResource::class) ? app(IssueResource::class) : new class extends IssueResource
    {
        public ?Closure $save = null;

        public ?Closure $delete = null;

        public ?Closure $button = null;

        /** @var list<string> */
        public array $calls = [];

        public function beforeSave(Model $issue): void
        {
            $this->calls[] = 'beforeSave';
        }

        public function saveRecord(Model $issue, array $inputs): void
        {
            $this->calls[] = 'saveRecord';
            $this->save === null ? parent::saveRecord($issue, $inputs) : ($this->save)($issue);
        }

        public function afterSave(Model $issue): void
        {
            $this->calls[] = "afterSave {$issue->title}";
        }

        public function beforeDelete(Model $issue): void
        {
            $this->calls[] = 'beforeDelete';
        }

        public function deleteRecord(Model $issue): bool
        {
            $this->calls[] = 'deleteRecord';

            return $this->delete === null ? parent::deleteRecord($issue) : (bool) ($this->delete)($issue);
        }

        public function afterDelete(Model $issue): void
        {
            $this->calls[] = "afterDelete {$issue->title}";
        }

        public function table(Columns $issue): Table
        {
            $delete = DeleteAction::make();

            return Table::make([TextColumn::make($issue->title)])
                ->recordActions([$this->button === null ? $delete : $delete->deleteUsing($this->button)])
                ->toolbarActions([DeleteBulkAction::make()]);
        }
    };
    foreach (['save' => $save, 'delete' => $delete, 'button' => $button, 'calls' => []] as $name => $value) {
        data_set($resource, $name, $value);
    }
    app()->instance(IssueResource::class, $resource);
}

/** @return list<string> */
function calls(): array
{
    /** @var list<string> */
    return data_get(app(IssueResource::class), 'calls');
}

function erase(): Closure
{
    return fn (Issue $issue): bool => $issue->update(['title' => 'Withdrawn', 'note' => null]);
}

it('saves through the write of the resource, between the hooks, and tells what it changed', function (Closure $save) {
    Event::fake([RecordUpdated::class]);
    [$issue] = twoIssues();
    rewrite($save);

    relate("issues/{$issue->id}", ['title' => 'Summer'], 'patch', etag($issue, 0))->assertRedirect("/newsroom/forge/issues/{$issue->id}/edit");

    expect($issue->refresh()->only('title', 'note', 'revision'))->toBe(['title' => 'Summer', 'note' => 'summer', 'revision' => 1])
        ->and(calls())->toBe(['beforeSave', 'saveRecord', 'afterSave Summer']);
    Event::assertDispatchedOnce(RecordUpdated::class);
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->record->is($issue) && array_diff_key($event->changes, ['updated_at' => true]) === ['title' => 'Summer', 'note' => 'summer']);
})->with([
    'on the record' => [fn (Issue $issue) => $issue->fill(['note' => strtolower($issue->title)])->saveOrFail()],
    'in two saves' => [function (Issue $issue) {
        $issue->saveOrFail();
        $issue->update(['note' => strtolower($issue->title)]);
    }],
    'through a query' => [fn (Issue $issue) => Issue::query()->whereKey($issue->id)->update(['title' => $issue->title, 'note' => strtolower($issue->title)])],
    'through a query that counts it' => [fn (Issue $issue) => Issue::query()->whereKey($issue->id)->update(['title' => $issue->title, 'note' => strtolower($issue->title), 'revision' => $issue->revision])],
]);

it('keeps the policy, the lock, the version and the tenant around a save of the host\'s', function () {
    [$issue, $theirs, $editor, $forge] = twoIssues();
    $save = fn (string $title = 'Mine', ?Issue $of = null, ?int $version = null) => relate('issues/'.($of ?? $issue)->id, ['title' => $title], 'patch', $version === null ? '*' : etag($issue, $version));
    rewrite(fn (Issue $issue) => $issue->saveOrFail());

    $save(of: $theirs)->assertNotFound();
    $save()->assertRedirect();
    $save('Stale', version: 0)->assertSessionHas('inertia.flash_data.conflict');
    expect($issue->refresh()->title)->toBe('Mine');

    $issue->update(['title' => 'Archived']);
    $save()->assertConflict();
    $issue->update(['title' => 'Spring']);
    $editor->update(['role' => 'proofreader']);
    $save()->assertForbidden();
    expect(calls())->toBe(['beforeSave', 'saveRecord', 'afterSave Mine']);

    // A host's mistake, which the panel rolls back.
    $editor->update(['role' => 'editor']);
    rewrite(fn (Issue $issue) => Issue::query()->whereKey($issue->id)->update(['title' => 'Given away', 'publication_id' => $theirs->publication_id]));
    $save()->assertForbidden();
    expect($issue->refresh()->only('title', 'publication_id'))->toBe(['title' => 'Spring', 'publication_id' => $forge->id]);
});

it('deletes through the write of the resource, which may keep the row', function (string $from) {
    Event::fake([RecordDeleted::class]);
    [$issue] = twoIssues();
    rewrite(delete: erase());

    $from === 'row'
        ? relate("issues/{$issue->id}/actions/delete")->assertSessionHas('inertia.flash_data.toasts.0.title', 'Issue deleted')
        : relate('issues/bulk-actions/delete', ['keys' => [(string) $issue->id], 'input' => []])->assertRedirect();

    // An edit form that was open before the delete doesn't write the old values back.
    expect($issue->refresh()->only('title', 'revision'))->toBe(['title' => 'Withdrawn', 'revision' => 1])
        ->and(calls())->toBe(['beforeDelete', 'deleteRecord', 'afterDelete Withdrawn'])
        ->and(data_get(session('inertia.flash_data'), 'toasts.0.actions'))->toBeNull();
    Event::assertDispatchedOnce(RecordDeleted::class);
})->with(['row', 'toolbar']);

it('keeps the policy, the tenant and the refusal around a delete of the host\'s', function () {
    [$issue, $theirs, $editor, $forge] = twoIssues();
    $delete = fn (Issue $of) => relate("issues/{$of->id}/actions/delete");
    rewrite(delete: erase());
    $delete($theirs)->assertNotFound();
    $editor->update(['role' => 'proofreader']);
    $delete($issue)->assertForbidden();
    expect(calls())->toBe([])->and($issue->refresh()->title)->toBe('Spring');

    $editor->update(['role' => 'editor']);
    foreach ([fn (Issue $issue): bool => $issue->update(['publication_id' => $theirs->publication_id]), fn (Issue $issue): bool => (bool) Issue::query()->whereKey($issue->id)->update(['publication_id' => $theirs->publication_id])] as $move) {
        rewrite(delete: $move);
        $delete($issue)->assertForbidden();
        expect($issue->refresh()->publication_id)->toBe($forge->id);
    }
    rewrite(delete: fn (): bool => false);
    $delete($issue)->assertConflict();
    expect(calls())->toBe(['beforeDelete', 'deleteRecord']);
});

it('deletes through the write of one button, and from the toolbar through the resource\'s', function () {
    [$issue, , , $forge] = twoIssues();
    rewrite(button: erase());

    relate("issues/{$issue->id}/actions/delete");
    expect($issue->refresh()->title)->toBe('Withdrawn')->and(calls())->toBe(['beforeDelete', 'afterDelete Withdrawn']);

    relate('issues/bulk-actions/delete', ['keys' => [(string) $issue->id], 'input' => []]);
    expect(Issue::query()->whereBelongsTo($forge)->count())->toBe(0);
});

it('saves the modal of a simple resource through its Edit button', function () {
    [, , $editor, $forge] = twoIssues();
    app()->instance(TagResource::class, new class extends TagResource
    {
        public function table(Columns $tag): Table
        {
            return Table::make([TextColumn::make($tag->name)])->recordActions([EditAction::make()->saveUsing(fn (Tag $tag) => $tag->fill(['name' => strtolower($tag->name)])->saveOrFail())]);
        }
    });
    $tag = Tag::query()->create(['publication_id' => $forge->id, 'name' => 'rust']);

    relate("tags/{$tag->id}", ['name' => 'Crab'], 'patch')->assertSessionHasNoErrors();
    expect($tag->refresh()->name)->toBe('crab');
    $editor->update(['role' => 'proofreader']);
    relate("tags/{$tag->id}", ['name' => 'Ferris'], 'patch')->assertForbidden();
    expect($tag->refresh()->name)->toBe('crab');
});

it('leads where the panel says after a create and a save, unless the resource or a section does', function () {
    [$issue] = twoIssues();
    $panel = Panel::make('newsroom')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->resources([IssueResource::class])
        ->resourceCreatePageRedirect(RedirectPage::View)->resourceEditPageRedirect(RedirectPage::Index)->definition();
    app()->instance(PanelDefinition::class, $panel);
    app()->forgetInstance(Panels::class);
    app(Panels::class)->add($panel);
    app()->instance(IssueResource::class, new class extends IssueResource
    {
        public function createPageRedirect(Model $issue): ?RedirectPage
        {
            return $issue->title === 'Autumn' ? RedirectPage::Index : null;
        }

        public function editPageRedirect(Model $issue): ?RedirectPage
        {
            return $issue->title === 'Autumn' ? RedirectPage::View : null;
        }
    });
    $list = '/newsroom/forge/issues';

    relate('issues', ['title' => 'Winter'])->assertRedirect("{$list}/".Issue::query()->where('title', 'Winter')->sole()->id);
    relate("issues/{$issue->id}", ['title' => 'Summer'], 'patch')->assertRedirect($list);
    relate("issues/{$issue->id}?_section=1&list=page%3D2", ['title' => 'Summer 2'], 'patch')->assertRedirect("{$list}/{$issue->id}/edit?list=page%3D2");
    relate("issues/{$issue->id}?_autosave=1", ['title' => 'Summer 3'], 'patch')->assertRedirect("{$list}/{$issue->id}/edit");

    relate('issues', ['title' => 'Autumn'])->assertRedirect($list);
    relate("issues/{$issue->id}", ['title' => 'Autumn'], 'patch')->assertRedirect("{$list}/{$issue->id}");
});

it('says what the resource says once a record is created or saved, or nothing', function () {
    [$issue] = twoIssues();
    app()->instance(IssueResource::class, new class extends IssueResource
    {
        public function createdNotification(Model $issue, Notification $notification): Notification
        {
            return Notification::make("{$issue->title} is planned");
        }

        public function savedNotification(Model $issue, Notification $notification): ?Notification
        {
            return $issue->title === 'Quiet' ? null : $notification->body('Its writers know.');
        }
    });

    relate('issues', ['title' => 'Winter'])->assertSessionHas('inertia.flash_data.toasts.0.title', 'Winter is planned');
    session()->forget('inertia.flash_data');
    relate("issues/{$issue->id}", ['title' => 'Summer'], 'patch')->assertSessionHas('inertia.flash_data.toasts.0', fn (array $toast): bool => $toast['title'] === 'Issue saved' && $toast['body'] === 'Its writers know.' && data_get($toast, 'actions.0.name') === 'view');
    session()->forget('inertia.flash_data');
    relate("issues/{$issue->id}", ['title' => 'Quiet'], 'patch')->assertSessionMissing('inertia.flash_data.toasts');
});
