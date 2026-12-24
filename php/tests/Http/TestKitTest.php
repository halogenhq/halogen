<?php

declare(strict_types=1);

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\Status as ToastStatus;
use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Desk\Assign;
use Halogen\Tests\Fixtures\Desk\Publish;
use Halogen\Tests\Fixtures\Desk\StoryResource;
use Halogen\Tests\Fixtures\Desk\SyncFeed;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use PHPUnit\Framework\AssertionFailedError;
use PHPUnit\Framework\ExpectationFailedException;

use function Pest\Laravel\actingAs;

uses(DeskTestCase::class);

it('reads a list as the user sees it', function () {
    /** @var DeskTestCase $this */
    [$rust, $go] = [article(['title' => 'Rust']), article(['title' => 'Go', 'featured' => true])];
    actingAs(user('admin'));
    $stories = $this->panel('desk')->resource(StoryResource::class);
    $post = new Columns(Post::class);

    $stories->index()
        ->assertComponent(PageComponent::ResourcesIndex)
        ->assertCountTableRecords(2)
        ->assertTableColumnExists($post->title)
        ->assertTableColumnDoesNotExist($post->fee)
        ->assertTableColumnState($post->title, 'Rust', $rust)
        ->assertRecordAllowed(RecordAbility::Update, $rust)
        ->assertRecordActionVisible(Publish::class, $rust)
        ->assertRecordActionVisible(DeleteAction::class, $rust)
        ->assertRecordActionHidden(DeleteAction::class, $go)
        ->assertRecordActionHasUrl(UrlAction::make('Read'), "/blog/{$rust->id}", $rust)
        ->assertBulkActionVisible(DeleteBulkAction::class)
        ->assertBulkActionHidden(Publish::class)
        ->assertHeaderActionVisible(SyncFeed::class)
        ->assertHeaderActionHidden(Assign::class);
    expect(fn () => $stories->index()->assertPageActionHidden(Assign::class))->toThrow(ExpectationFailedException::class, 'use assertHeaderActionVisible()');
    $stories->search('rust')->index()->assertCanSeeTableRecords($rust)->assertCanNotSeeTableRecords($go);
});

it('writes as the form does, and reads what the page then says', function () {
    /** @var DeskTestCase $this */
    $user = user('admin');
    actingAs($user);
    $stories = $this->panel('desk')->resource(StoryResource::class);
    $post = new Columns(Post::class);

    $stories->create()->assertFormFieldVisible($post->title)->assertFormFieldEnabled($post->title)->assertFormFieldDoesNotExist($post->status);
    $stories->store(['title' => ''])->assertInvalid(['title', 'author_id']);
    $stories->validate(['title' => str_repeat('a', 30)], only: [$post->title])->assertOnlyInvalid(['title']);
    $stories->store(['title' => 'Rust', 'author_id' => $user->id])->assertSaved()->assertNotified(ToastStatus::Success);
    $stored = Post::query()->firstOrFail();
    $stories->update($stored, ['title' => 'Rust 2', 'author_id' => $user->id])->assertSaved();
    expect($stored->refresh()->title)->toBe('Rust 2');
    $stories->options($post->author_id, 'nobody')->assertOk()->assertExactJson([]);
});

it('runs the actions of a record, of the list and of a selection', function () {
    /** @var DeskTestCase $this */
    $post = article(['title' => 'Rust']);
    $other = article(['title' => 'Go']);
    actingAs(user('admin'));
    $stories = $this->panel('desk')->resource(StoryResource::class);

    $stories->callAction(Publish::class, $post, ['title' => ''])->assertInvalid('title');
    $stories->callAction(Publish::class, $post, ['title' => 'Rust'])->assertSaved()->assertNotified(ToastStatus::Success, 'Published.');
    expect($post->refresh()->status)->toBe(Status::Published);
    $stories->callResourceAction(SyncFeed::class, ['url' => 'nope'])->assertInvalid('url');
    $stories->search('go')->callBulkActionOnMatching(DeleteBulkAction::class)->assertSaved();
    expect(Post::query()->whereKey($other)->exists())->toBeFalse()->and(Post::query()->count())->toBe(1);
    $stories->callBulkAction(DeleteBulkAction::class, [$post])->assertSaved();
    expect(Post::query()->count())->toBe(0);
});

it('says what the page has where an assertion fails', function () {
    /** @var DeskTestCase $this */
    $post = article(['title' => 'Rust']);
    actingAs(user('admin'));
    $stories = $this->panel('desk')->resource(StoryResource::class);
    $page = $stories->index();

    expect(fn () => $page->assertTableColumnExists('status'))->toThrow(ExpectationFailedException::class, 'at /desk/stories should have the column [status] and has title.')
        ->and(fn () => $page->assertFormFieldExists('status'))->toThrow(ExpectationFailedException::class, 'should have the field [status] and has title')
        ->and(fn () => $page->assertCanSeeTableRecords('99'))->toThrow(ExpectationFailedException::class, "should list the records 99 and lists {$post->id}")
        ->and(fn () => $stories->show('99')->assertComponent(PageComponent::ResourcesView))->toThrow(ExpectationFailedException::class, '(404: Not Found)');
    $stories->show('99')->assertNotFound();
    auth()->logout();
    expect(fn () => $stories->index())->toThrow(AssertionFailedError::class, 'it has the status 302 and leads to http://localhost/desk/login');
});
