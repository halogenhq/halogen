<?php

declare(strict_types=1);

use App\Admin\PostResource;
use App\Enums\Role;
use App\Enums\Stage;
use App\Models\Post;
use App\Models\User;
use Halogen\Accounts\PersonalData;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\SavedViews\SavedView;
use Halogen\Schema\AiScope;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Tests\TestCase;

it('erases a colleague from what the panels keep, and nobody else', function () {
    /** @var TestCase $this */
    $post = Post::query()->forceCreate([
        'publication_id' => magazine()->id,
        'user_id' => persona(Role::Contributor)->id,
        'reviewer_id' => persona(Role::Editor)->id,
        'title' => 'How the index moved',
        'slug' => 'how-the-index-moved',
        'stage' => Stage::InReview,
        'content' => '<p>Begin small.</p>',
    ])->refresh();
    $desk = $this->panel(tenant: magazine())->resource(PostResource::class);
    [$linh, $minh] = [persona(Role::Admin), persona(Role::Editor)];
    foreach ([Role::Admin, Role::Editor] as $role) {
        actAs($role);
        $desk->saveView('Mine')->assertRedirect();
        $desk->postMessage($post, "Ask me on 555-0142, {$role->value}.", [$linh->id, $minh->id])->assertCreated();
    }
    ActivityLogEntry::query()->forceCreate(['user_id' => (string) $minh->id, 'panel' => 'admin', 'event' => 'updated', 'changes' => []]);
    app(AccessTokens::class)->create('admin', $minh, 'Script', Grant::make(AiScope::Read));

    expect(Artisan::call('halogen:forget-user', ['id' => $minh->id]))->toBe(0);

    $messages = DB::table('halogen_discussion_messages')->where('context_key', (string) $post->id)->orderBy('id')->get();
    expect($messages->pluck('user_id')->all())->toBe([$linh->id, null])
        ->and($messages->pluck('body')->all())->toBe(['Ask me on 555-0142, '.Role::Admin->value.'.', ''])
        ->and($messages[0]->deleted_at)->toBeNull()
        ->and($messages[1]->deleted_at)->not->toBeNull()
        ->and($messages->map(fn (object $message): mixed => json_decode($message->mentions, true))->flatten()->contains($minh->id))->toBeFalse()
        ->and(SavedView::query()->where('user_id', $linh->id)->exists())->toBeTrue()
        ->and(SavedView::query()->where('user_id', $minh->id)->exists())->toBeFalse()
        ->and(ActivityLogEntry::query()->where('user_id', (string) $minh->id)->exists())->toBeFalse()
        ->and(DB::table('halogen_access_tokens')->where('tokenable_id', $minh->id)->exists())->toBeFalse()
        ->and($minh->fresh())->not->toBeNull()
        ->and(array_sum(app(PersonalData::class)->forget(User::class, $minh->id)))->toBe(0);
});

it('erases nobody for what is no ID', function () {
    expect(Artisan::call('halogen:forget-user', ['id' => 'leaver@example.com']))->toBe(1)
        ->and(Artisan::call('halogen:forget-user', ['id' => '1', '--panel' => 'nowhere']))->toBe(1);
});
