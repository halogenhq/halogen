<?php

declare(strict_types=1);

use Halogen\Form\Markdown;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\DeskTestCase;
use Halogen\Tests\Fixtures\Desk\Assign;
use Halogen\Tests\Fixtures\Desk\CopyAuthor;
use Halogen\Tests\Fixtures\Desk\Retitle;
use Halogen\Tests\Fixtures\Desk\StoryResource;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\MigratedTables;
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Pagination\Cursor;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Notification as Notifications;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Str;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(DeskTestCase::class);

/** @return array<string, mixed> The page of messages that the bell asks for as it opens. */
function bell(?string $cursor = null): array
{
    $query = $cursor === null ? '' : '?'.http_build_query(['notifications' => $cursor]);
    $page = json_decode((string) get("/desk/stories{$query}", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'databaseNotifications'])->assertOk()->getContent());
    expect(Contract::problems('contract/v1/shared.schema.json#/$defs/DatabaseNotificationPage', data_get($page, 'props.databaseNotifications')))->toBe([]);

    return wire($page);
}

function unread(): mixed
{
    return data_get(wire(propsOf(get('/desk/stories'), 'ResourcesIndexProps')), 'unreadDatabaseNotificationsCount');
}

it('toasts with its icon, its colors, its time and its buttons', function () {
    actingAs(user('admin'));
    get('/desk/stories');
    Notification::make('Export ready')->body(Markdown::make('**Two** files <script>'))->status(Status::Success)->icon(Icon::Download)->iconColor(Color::Success)->duration(10)
        ->actions([NotificationAction::make('Download it')->url('/exports/1')->openUrlInNewTab()->button()->icon(Icon::File)->tooltip('A ZIP')->close()])->send();
    Notification::make('Again')->persistent()->send();
    $flash = Session::get('inertia.flash_data');

    expect(Contract::problems('contract/v1/flash.schema.json#/$defs/Flash', json_decode((string) json_encode($flash))))->toBe([])
        ->and(data_get($flash, 'toasts.0'))->toEqual([
            'title' => 'Export ready', 'bodyHtml' => '<strong>Two</strong> files ', 'status' => 'success', 'icon' => 'download', 'iconColor' => 'success', 'duration' => 10000,
            'actions' => [['label' => 'Download it', 'name' => 'download-it', 'requiresConfirmation' => false, 'url' => '/exports/1', 'openUrlInNewTab' => true, 'view' => 'button', 'icon' => 'file', 'tooltip' => 'A ZIP', 'close' => true]],
        ])
        ->and(data_get($flash, 'toasts.1'))->toEqual(['title' => 'Again', 'status' => 'info', 'duration' => 'persistent'])
        ->and(array_keys((array) data_get($flash, 'iconNodes')))->toEqualCanonicalizing(['download', 'file']);
    Session::forget('inertia.flash_data');
});

it('keeps a message for one user, in their language, and shows it to no other', function () {
    [$ada, $bob] = [user('admin'), user('admin', 'bob@example.com')];
    $words = fn (): string => app()->getLocale() === 'vi' ? 'Đã đăng' : 'Published';
    $bob->setAttribute('locale', 'vi');
    Notification::make($words)->icon(Icon::Send)->actions([NotificationAction::make($words)->url('/desk/stories/1')->markAsRead()])->sendToDatabase([$ada, $bob]);

    actingAs($ada);
    $page = bell();
    expect(unread())->toBe(1)
        ->and(data_get($page, 'props.databaseNotifications.data.*.notification.title'))->toBe(['Published'])
        ->and(array_keys((array) data_get($page, 'props.databaseNotifications.iconNodes')))->toBe(['send'])
        ->and(app()->getLocale())->toBe('en')
        ->and(DatabaseNotification::query()->where('notifiable_id', $bob->getKey())->value('data'))->toMatchArray(['title' => 'Đã đăng']);
});

it('shows no message of the application\'s own notifications', function () {
    actingAs($ada = user('admin'));
    $ada->notifications()->create(['id' => (string) Str::uuid(), 'type' => 'App\Notifications\InvoicePaid', 'data' => ['amount' => 1]]);

    expect(unread())->toBe(0)->and(data_get(bell(), 'props.databaseNotifications.data'))->toBe([]);
    from('/desk/stories')->delete('/desk/database-notifications')->assertRedirect('/desk/stories');
    expect($ada->notifications()->count())->toBe(1);
});

it('marks, removes and clears the messages of the user alone', function () {
    [$ada, $bob] = [user('admin'), user('admin', 'bob@example.com')];
    Notification::make('One')->sendToDatabase([$ada, $bob]);
    Notification::make('Two')->sendToDatabase($ada);
    $id = fn (User $user): string => $user->notifications()->reorder('id')->firstOrFail()->id;
    actingAs($ada);

    foreach ([$id($bob), (string) Str::uuid(), '1', '01JAAAAAAAAAAAAAAAAAAAAAAA'] as $other) {
        from('/desk/stories')->patchJson("/desk/database-notifications/{$other}", ['read' => true])->assertNotFound();
        from('/desk/stories')->deleteJson("/desk/database-notifications/{$other}")->assertNotFound();
    }
    from('/desk/stories')->patchJson("/desk/database-notifications/{$id($ada)}")->assertJsonValidationErrorFor('read');
    from('/desk/stories')->patch("/desk/database-notifications/{$id($ada)}", ['read' => true])->assertStatus(303)->assertRedirect('/desk/stories');
    expect(unread())->toBe(1)->and($bob->unreadNotifications()->count())->toBe(1);
    from('/desk/stories')->patch("/desk/database-notifications/{$id($ada)}", ['read' => false]);
    expect(unread())->toBe(2);
    from('/desk/stories')->patch('/desk/database-notifications')->assertStatus(303);
    expect(unread())->toBe(0);
    from('/desk/stories')->delete("/desk/database-notifications/{$id($ada)}");
    expect($ada->notifications()->count())->toBe(1);
    from('/desk/stories')->delete('/desk/database-notifications');
    expect($ada->notifications()->count())->toBe(0)->and($bob->unreadNotifications()->count())->toBe(1);
});

it('asks a guest to log in', function () {
    get('/desk/login')->assertOk();
    expect(array_key_exists('unreadDatabaseNotificationsCount', wire(data_get(pageOf(get('/desk/login')), 'props'))))->toBeFalse();
    from('/desk/login')->patchJson('/desk/database-notifications')->assertUnauthorized();
});

it('pages through them from the newest, and starts over from a cursor that it did not give', function () {
    actingAs($ada = user('admin'));
    foreach (range(1, 23) as $at) {
        Date::setTestNow("2026-12-09 10:00:{$at}");
        Notification::make("Message {$at}")->sendToDatabase($ada);
    }
    $titles = fn (array $page): array => (array) data_get($page, 'props.databaseNotifications.data.*.notification.title');
    $first = bell();
    $next = data_get($first, 'scrollProps.databaseNotifications.nextPage');
    assert(is_string($next));

    expect($titles($first))->toHaveCount(20)->and($titles($first)[0])->toBe('Message 23')
        ->and($titles(bell($next)))->toBe(['Message 3', 'Message 2', 'Message 1'])
        ->and(data_get(bell($next), 'scrollProps.databaseNotifications.nextPage'))->toBeNull();
    foreach (['nonsense', (new Cursor(['id' => 1]))->encode(), (new Cursor(['created_at' => 'today', 'id' => (string) Str::uuid()]))->encode(), (new Cursor(['created_at' => ['x'], 'id' => 'x']))->encode()] as $forged) {
        expect($titles(bell($forged)))->toBe($titles($first));
    }
});

it('shows the page where the messages can\'t be read', function () {
    actingAs(user('admin'));
    Schema::drop('notifications');
    MigratedTables::$paths = [];
    expect(unread())->toBeNull();
});

it('refuses a URL that a browser would run, and keeps nothing', function (Closure $action) {
    expect($action)->toThrow(InvalidArgumentException::class);
})->with([
    'a link' => [fn () => NotificationAction::make('Open')->url("java\tscript:alert(1)")],
    'a run' => [fn () => NotificationAction::make('Run')->runUrl('javascript:alert(1)')],
    'a run by mail' => [fn () => NotificationAction::make('Run')->runUrl('mailto:ada@example.com')],
]);

it('runs an action of a record from a button, under the action\'s own authorization', function () {
    $post = article(['title' => 'Draft']);
    actingAs(user('admin'));
    get('/desk/stories');
    $url = StoryResource::runUrl($post, CopyAuthor::class);
    expect($url)->toBe("/desk/stories/{$post->id}/actions/copy-author")
        ->and(fn () => StoryResource::runUrl($post, Assign::class))->toThrow(LogicException::class, 'has no place for')
        ->and(fn () => StoryResource::runUrl($post, Retitle::class))->toThrow(LogicException::class, 'requires the version');
    from('/desk/stories')->post($url)->assertRedirect('/desk/stories')->assertInertiaFlash('toasts.0.status', 'success');
    Session::flush();
    actingAs(user('proofreader', 'bob@example.com'));
    from('/desk/stories')->post($url)->assertInertiaFlashMissing('toasts');
});

it('takes a message along with the transaction that rolls back', function () {
    $ada = user('admin');
    try {
        DB::transaction(function () use ($ada): never {
            Notification::make('Published')->sendToDatabase($ada);
            Notification::make('Published')->queueToDatabase($ada);
            throw new RuntimeException('No.');
        });
    } catch (RuntimeException) {
    }

    expect($ada->notifications()->count())->toBe(0);
    Notification::make('Published')->queueToDatabase($ada);
    expect($ada->notifications()->count())->toBe(1);
});

it('is asserted over Laravel\'s fake', function () {
    [$ada, $bob] = [user('admin'), user('admin', 'bob@example.com')];
    Notifications::fake();
    Notification::make('Published')->sendToDatabase($ada);

    DeskTestCase::assertDatabaseNotificationSent($ada, 'Published');
    DeskTestCase::assertDatabaseNotificationNotSent($bob);
    expect(DatabaseNotification::query()->count())->toBe(0);
});
