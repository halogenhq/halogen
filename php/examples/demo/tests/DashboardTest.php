<?php

declare(strict_types=1);

use App\Admin\Widgets\AudienceGrowth;
use App\Admin\Widgets\AudienceOverview;
use App\Admin\Widgets\NewSubscribers;
use App\Admin\Widgets\NextMeetup;
use App\Admin\Widgets\PendingComments;
use App\Admin\Widgets\PostsByCategory;
use App\Admin\Widgets\PostsPerWeek;
use App\Admin\Widgets\SignUps;
use App\Admin\Widgets\SubscribersByStatus;
use App\Admin\Widgets\WriterFees;
use App\Enums\Role;
use App\Enums\SubscriberStatus;
use App\Models\Category;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Gate;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\travelTo;

function title(): Publication
{
    return Publication::query()->where('slug', 'forge')->firstOrFail();
}

it('opens on the figures that each role may read', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Admin));
    $this->panel(tenant: title())->get()
        ->assertWidgetVisible(AudienceOverview::class)->assertWidgetVisible(WriterFees::class)->assertWidgetVisible(NewSubscribers::class);
    Post::query()->update(['published' => false]);
    Post::query()->whereBelongsTo(title())->oldest('id')->firstOrFail()->forceFill(['published' => true, 'published_at' => now(), 'fee' => 1_500_000])->save();
    expect(array_column($this->panel(tenant: title())->widgetData(WriterFees::class)['stats'], 'value'))->toBe([1_500_000, 1_500_000]);

    actingAs(persona(Role::Contributor));
    $home = $this->panel(tenant: title());
    $home->get()->assertWidgetHidden(WriterFees::class)->assertWidgetHidden(NewSubscribers::class)->assertWidgetVisible(PendingComments::class);
    expect($home->widgetData(AudienceOverview::class)['stats'])->toHaveCount(2)
        ->and(data_get($home->get()->prop('dashboard'), 'filters.components.*.name'))->not()->toContain('category_id');
});

it('counts the posts by section, and by the subsections of one', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Editor));
    $home = $this->panel(tenant: title());
    $section = Category::query()->whereBelongsTo(title())->whereNull('parent_id')->oldest('id')->firstOrFail();
    $published = Post::query()->whereBelongsTo(title())->where('published', true);

    expect(array_sum(data_get($home->widgetData(PostsByCategory::class), 'datasets.0.data')))->toBe($published->count())
        ->and(array_sum(data_get($home->widgetData(PostsByCategory::class, "?filters[category_id]={$section->id}"), 'datasets.0.data')))->toBe($published->clone()->where('category_id', $section->id)->count())
        ->and(data_get($home->widgetData(NewSubscribers::class, 'audience?filters[from]=2026-12-01&filters[to]=2026-12-07'), 'datasets.0.data'))->toHaveCount(7);
});

it('covers one period with the new subscribers, their line and their chart', function () {
    /** @var TestCase $this */
    Subscriber::query()->whereBelongsTo(title())->delete();
    travelTo('2026-12-21 10:30:00');
    // The editor's clock is Hanoi's, where the last 7 days start on December 15.
    foreach (['2026-12-18 09:00', '2026-12-14 17:00', '2026-12-14 16:00', '2026-12-14 09:00', '2026-10-01 09:00'] as $i => $joined) {
        (new Subscriber)->forceFill(['publication_id' => title()->id, 'email' => "reader{$i}@example.com", 'first_name' => 'Mai', 'status' => SubscriberStatus::Subscribed, 'created_at' => $joined])->save();
    }
    actingAs(persona(Role::Editor));
    $home = $this->panel(tenant: title());
    $covered = function (string $period) use ($home): array {
        $stat = data_get($home->widgetData(AudienceOverview::class, "?filters[period]={$period}"), 'stats.0');

        return [data_get($stat, 'value'), data_get($stat, 'comparison.change'), data_get($stat, 'comparison.days'), array_sum(data_get($stat, 'chart')), count(data_get($stat, 'chart'))];
    };

    // The days before end at the same time of their last day, so the reader of 23:00 is in neither.
    expect($covered('week'))->toEqual([2, 1, 7, 2, 7])
        ->and($covered(''))->toEqual([4, null, 30, 4, 30])
        ->and($covered('quarter'))->toEqual([5, null, 90, 5, 90])
        ->and($covered('decade'))->toEqual([4, null, 30, 4, 30])
        ->and(data_get($home->widgetData(NewSubscribers::class, '?filters[period]=week'), 'datasets.0.data'))->toHaveCount(7)
        ->and(data_get($this->panel(tenant: title())->widgetData(SignUps::class, 'subscribers?sign-ups[range]=mtd'), 'stats.0.range'))->toBe('mtd');
});

it('leads from the charts and the waiting comments to the lists behind them, for those who may open them', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Editor));
    $home = $this->panel(tenant: title());
    $sections = fn (string $query = ''): mixed => data_get($home->widgetData(PostsByCategory::class, $query), 'datasets.0.urls');
    $section = Category::query()->whereBelongsTo(title())->whereNull('parent_id')->oldest('id')->firstOrFail();

    expect($sections())->toContain("http://localhost/admin/forge/posts?filter%5Bpublished%5D=true&filter%5Bcategory%5D={$section->id}")
        ->and($sections('?filters[period]=week'))->toBeNull()
        ->and(data_get($home->widgetData(NewSubscribers::class, 'audience?filters[from]=2026-12-01&filters[to]=2026-12-02'), 'datasets.0.urls'))
        ->toBe(['http://localhost/admin/forge/subscribers?filter%5Bcreated_at%5D=2026-12-01..2026-12-01', 'http://localhost/admin/forge/subscribers?filter%5Bcreated_at%5D=2026-12-02..2026-12-02'])
        ->and($home->widgetData(PendingComments::class)['listUrl'])->toBe('http://localhost/admin/forge/comments');

    Gate::before(fn ($user, string $ability, array $arguments): ?bool => $ability === 'viewAny' && $arguments[0] === Post::class ? false : null);
    expect($sections())->toBeNull();
});

it('shows the next meetup on its venue\'s map', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Editor));
    $home = $this->panel(tenant: title());
    $last = Meetup::query()->latest('starts_at')->firstOrFail();
    travelTo($last->starts_at->subHour());

    expect($home->widgetData(NextMeetup::class))->toMatchArray(['title' => $last->title, 'startsAt' => $last->starts_at->toIso8601ZuluString()]);
    travelTo(now()->addDay());
    expect($home->widgetData(NextMeetup::class))->toMatchArray(['title' => null, 'calendarUrl' => null]);
});

it('keeps the audience\'s page to those who may read it, and removes the bounced readers of one title', function () {
    /** @var TestCase $this */
    Subscriber::query()->update(['status' => SubscriberStatus::Bounced]);
    $others = Subscriber::query()->whereNot('publication_id', title()->id)->count();
    actingAs(persona(Role::Author));
    get('/admin/forge/audience')->assertForbidden();
    from('/admin/forge')->post('/admin/forge/audience/actions/remove-bounced-readers')->assertForbidden();

    actingAs(persona(Role::Moderator));
    $this->panel(tenant: title())->get('audience')->assertWidgetVisible(NewSubscribers::class)->assertProp('dashboard.filtersInModal', true);
    from('/admin/forge/audience')->post('/admin/forge/audience/actions/remove-bounced-readers')->assertRedirect();
    expect(Subscriber::query()->count())->toBe($others)->and($others)->toBeGreaterThan(0);
});

it('draws charts above the posts and the subscribers', function () {
    /** @var TestCase $this */
    actingAs($editor = persona(Role::Editor));
    $panel = $this->panel(tenant: title());
    $total = fn (string $path): int|float => array_sum(Arr::flatten(data_get($panel->widgetData(PostsPerWeek::class, $path), 'datasets.*.data')));
    $mine = Post::query()->whereBelongsTo($editor)->whereBelongsTo(title())->where('published', true)->where('published_at', '>', now('Asia/Ho_Chi_Minh')->startOfWeek()->subWeeks(7)->utc())->count();

    expect($total('posts?filter[mine]=true'))->toBe($mine)->and($total('posts'))->toBeGreaterThan($mine)
        ->and($panel->widgetData(AudienceGrowth::class, 'subscribers')['labels'])->toHaveCount(12)
        ->and($panel->widgetData(AudienceGrowth::class, 'subscribers?audience-growth[filter]=yearly')['labels'])->toHaveCount(10)
        ->and($panel->widgetData(SubscribersByStatus::class, 'subscribers')['labels'])->toHaveCount(count(SubscriberStatus::cases()));
});
