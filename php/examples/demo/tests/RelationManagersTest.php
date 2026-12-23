<?php

declare(strict_types=1);

use App\Admin\Actions\CancelMeetup;
use App\Admin\Actions\Publish;
use App\Admin\CategoryResource;
use App\Admin\MeetupResource;
use App\Admin\PostResource;
use App\Admin\RelationManagers\MeetupIssues;
use App\Admin\RelationManagers\PostComments;
use App\Admin\RelationManagers\PostTags;
use App\Admin\RelationManagers\SectionComments;
use App\Admin\RelationManagers\StaffBeats;
use App\Admin\RelationManagers\StaffPosts;
use App\Admin\RelationManagers\StaffReviews;
use App\Admin\RelationManagers\VenueMeetups;
use App\Admin\StaffResource;
use App\Admin\VenueResource;
use App\Enums\IssueStatus;
use App\Enums\Role;
use App\Models\AgendaItem;
use App\Models\Beat;
use App\Models\Category;
use App\Models\Comment;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Tag;
use App\Models\User;
use App\Models\Venue;
use Halogen\Action\AssociateAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Action\DissociateAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Status;
use Halogen\Testing\PanelTester;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patch;

function forge(TestCase $test): PanelTester
{
    return $test->panel(tenant: Publication::query()->where('slug', 'forge')->firstOrFail());
}

it("lists a meetup's agenda in its order on the View page alone, each slot read-only", function () {
    actAs(Role::Editor);
    $meetup = Meetup::query()->has('agendaItems')->oldest('id')->firstOrFail();
    $other = AgendaItem::query()->whereNot('meetup_id', $meetup->id)->firstOrFail();
    $slots = $meetup->agendaItems()->orderBy('position')->get();
    $slot = $slots->firstOrFail()->id;
    $url = "/admin/forge/meetups/{$meetup->id}";

    $shown = get("{$url}?relation=agenda_items")->assertOk()->inertiaProps('relationManager:agenda_items');
    $edited = get("{$url}/edit?relation=agenda_items")->assertOk()->inertiaProps('relationManagers');

    expect(data_get($shown, 'records.data.*.id'))->toBe($slots->modelKeys())->and(data_get($edited, '*.name'))->toBe(['issues']);
    getJson("{$url}/relations/agenda_items/{$slot}?operation=view")->assertOk()->assertJsonPath('record.id', $slot);
    getJson("{$url}/relations/agenda_items/{$other->id}?operation=view")->assertNotFound();
});

it("changes a staff member's beat with its section, and no colleague's", function () {
    actAs(Role::Admin);
    $sections = Category::query()->whereBelongsTo(Publication::query()->where('slug', 'forge')->firstOrFail());
    $beat = Beat::query()->whereIn('category_id', $sections->select('id'))->oldest('user_id')->oldest('category_id')->firstOrFail();
    $section = Category::query()->findOrFail($beat->category_id);
    $colleague = User::query()->whereKeyNot($beat->user_id)->firstOrFail();
    Beat::query()->where('category_id', $section->id)->whereNot('user_id', $beat->user_id)->delete();
    DB::table('category_user')->insert(['category_id' => $section->id, 'user_id' => $colleague->id, 'lead_editor' => false]);
    $url = "/admin/forge/staff/{$beat->user_id}/relations/categories/{$section->slug}";
    $saved = fn (int $user): mixed => DB::table('category_user')->where('category_id', $section->id)->where('user_id', $user)->value('since');

    getJson($url)->assertOk()->assertJsonPath('record.join_row.lead_editor', $beat->lead_editor);
    patch($url, ['name' => $section->name, 'slug' => $section->slug, 'join_row' => ['lead_editor' => true, 'since' => 'soon']])->assertSessionHasErrors('join_row.since');
    patch($url, ['name' => $section->name, 'slug' => $section->slug, 'join_row' => ['lead_editor' => true, 'since' => '2026-01-05', 'user_id' => $colleague->id]])->assertSessionHasNoErrors();

    expect((string) json_encode($saved($beat->user_id)))->toContain('2026-01-05')->and($saved($colleague->id))->toBeNull();
});

it("files a writer's posts under their staff record, each with an address of its own", function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $writer = persona(Role::Author);
    $posts = forge($this)->resource(StaffResource::class)->relationManager(StaffPosts::class, $writer);
    $post = new Columns(Post::class);

    $posts->table()->assertTableColumnDoesNotExist($post->fee)->assertHeaderActionVisible(CreateAction::class)->assertFormFieldVisible($post->stage);
    $posts->store(['title' => 'Hello from the desk', 'stage' => 'pitch'])->assertSaved();
    $created = Post::query()->latest('id')->firstOrFail();
    expect($created->user_id)->toBe($writer->id)->and($created->slug)->toBe('hello-from-the-desk');
    $posts->store(['title' => 'Hello from the desk', 'stage' => 'pitch'])->assertNotified(Status::Danger, 'Another post already has the address "hello-from-the-desk". Choose another title.');
    $posts->callAction(Publish::class, $created)->assertSaved();
    expect($created->refresh()->published)->toBeTrue();

    actAs(Role::Admin);
    $posts->table()->assertTableColumnExists($post->fee);
    forge($this)->resource(StaffResource::class)->edit(persona(Role::Moderator))->assertMissingProp('relationManagerBadges.posts');
    $this->get('/admin/forge/staff/'.persona(Role::Moderator)->id.'/relations/posts/1')->assertNotFound();
});

it('hands a draft to a reviewer, and offers no post that is out', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $writer = persona(Role::Author);
    $draft = Post::query()->where('publication_id', 1)->where('published', false)->whereNot('reviewer_id', $writer->id)->firstOrFail();
    $out = Post::query()->where('publication_id', 1)->where('published', true)->whereNot('reviewer_id', $writer->id)->firstOrFail();
    $reviews = forge($this)->resource(StaffResource::class)->relationManager(StaffReviews::class, $writer);

    $reviews->linkable(AssociateAction::class, $draft->title)->assertOk()->assertJsonPath('0.value', (string) $draft->id);
    $reviews->associate([$out])->assertInvalid('records');
    $reviews->associate([$draft])->assertSaved();
    $reviews->table()->assertCanSeeTableRecords($draft)->assertRecordActionVisible(DissociateAction::class, $draft);
    $reviews->callAction(DissociateAction::class, $draft)->assertSaved();
    expect($draft->refresh()->reviewer_id)->toBeNull();
});

it('records since when a colleague covers a section, and whether they lead it', function () {
    /** @var TestCase $this */
    actAs(Role::Admin);
    $member = User::query()->doesntHave('categories')->whereHas('publications')->firstOrFail();
    $section = Category::query()->where('publication_id', 1)->firstOrFail();
    $beats = forge($this)->resource(StaffResource::class)->relationManager(StaffBeats::class, $member);

    $beats->attach([$section], ['lead_editor' => true, 'since' => '2026-02-01'])->assertSaved();
    $row = $member->categories()->withPivot('lead_editor', 'since')->firstOrFail()->pivot;
    expect($row)->toBeInstanceOf(Beat::class)->and($row->lead_editor)->toBeTrue()->and($row->since?->toDateString())->toBe('2026-02-01');
    $beats->table()->assertCanSeeTableRecords($section)->assertTableColumnState('lead_editor', true, $section);
    $beats->callAction(DetachAction::class, $section)->assertSaved();
    expect($member->categories()->exists())->toBeFalse()->and(Category::query()->whereKey($section)->exists())->toBeTrue();
});

it("moderates a post's thread and a whole section's, and files no comment there", function () {
    /** @var TestCase $this */
    actAs(Role::Moderator);
    $comment = Comment::query()->whereHas('post', fn ($posts) => $posts->where('publication_id', 1)->whereNotNull('category_id'))->firstOrFail();
    $post = $comment->post()->firstOrFail();
    $elsewhere = Comment::query()->whereHas('post', fn ($posts) => $posts->where('publication_id', 1)->where('category_id', '!=', $post->category_id))->firstOrFail();
    $thread = forge($this)->resource(PostResource::class)->relationManager(PostComments::class, $post);
    $section = forge($this)->resource(CategoryResource::class)->relationManager(SectionComments::class, $post->category()->firstOrFail());

    $thread->table()->assertCanSeeTableRecords($comment)->assertHeaderActionHidden(CreateAction::class);
    $section->query('per_page', 100)->table()->assertCanNotSeeTableRecords($elsewhere)->assertHeaderActionHidden(CreateAction::class);
    foreach ([$thread, $section] as $manager) {
        $manager->store(['author_name' => 'Reader', 'body' => 'Thanks'])->assertNotified(Status::Danger);
    }
});

it('retags a post, and keeps the tags', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $post = Post::query()->where('publication_id', 1)->has('tags', '>=', 2)->firstOrFail();
    $tags = $post->tags()->get()->all();
    $manager = forge($this)->resource(PostResource::class)->relationManager(PostTags::class, $post);

    $manager->table()->assertCountTableRecords(count($tags))->assertBulkActionAllowed(DetachBulkAction::class, $tags[0]);
    $manager->callBulkAction(DetachBulkAction::class, $tags)->assertSaved();
    expect($post->tags()->exists())->toBeFalse()->and($tags[0]->fresh())->not->toBeNull();
    $manager->attach([$tags[0]])->assertSaved();
    expect($post->tags()->count())->toBe(1);
});

it('gives a post the title\'s own tag of the name or the handle', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $post = Post::query()->where('publication_id', 1)->firstOrFail();
    $post->tags()->detach();
    $tag = Tag::query()->where('publication_id', 1)->firstOrFail();
    $count = Tag::query()->count();
    $manager = forge($this)->resource(PostResource::class)->relationManager(PostTags::class, $post);

    $manager->store(['name' => $tag->name, 'handle' => 'another'])->assertSaved();
    $manager->store(['name' => 'Another', 'handle' => Str::upper($tag->handle)])->assertSaved();
    expect($post->tags()->pluck('post_tags.id')->all())->toBe([$tag->id])->and(Tag::query()->count())->toBe($count);

    $manager->store(['name' => 'Brand new', 'handle' => 'BrandNew'])->assertSaved();
    expect($post->tags()->pluck('handle')->all())->toContain('brandnew')->and(Tag::query()->count())->toBe($count + 1);
});

it('leaves an issue that is out as its readers have it', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $sent = Issue::query()->where('status', IssueStatus::Sent)->whereHasMorph('lead', Meetup::class)->firstOrFail();
    $issues = forge($this)->resource(MeetupResource::class)->relationManager(MeetupIssues::class, (int) $sent->lead_id);

    $issues->table()->assertRecordActionHidden(DissociateAction::class, $sent);
    $issues->update($sent, ['subject' => 'Another subject'])->assertNotified(Status::Danger, "This issue has been sent, so it can't change.");
    expect($sent->refresh()->subject)->not->toBe('Another subject');
});

it('calls off a meetup whose venue falls through', function () {
    /** @var TestCase $this */
    actAs(Role::Moderator);
    $meetup = Meetup::query()->whereNull('cancelled_at')->firstOrFail();
    $meetup->forceFill(['starts_at' => Date::now()->addWeek()])->save();
    $meetups = forge($this)->resource(VenueResource::class)->relationManager(VenueMeetups::class, Venue::query()->findOrFail($meetup->venue_id));

    $meetups->table()->assertRecordActionVisible(CancelMeetup::class, $meetup);
    $meetups->callAction(CancelMeetup::class, $meetup)->assertInvalid('reason');
    $meetups->callAction(CancelMeetup::class, $meetup, ['reason' => 'The hall is flooded.'])->assertSaved()->assertNotified(Status::Success, 'Meetup cancelled.');
    expect($meetup->refresh()->cancelled_at)->not->toBeNull();
    $meetups->table()->assertRecordActionHidden(CancelMeetup::class, $meetup);
});
