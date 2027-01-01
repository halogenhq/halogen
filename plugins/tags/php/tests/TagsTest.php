<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;
use Halogen\Eloquent\Columns;
use Halogen\Schema\AiScope;
use Halogen\Schema\Status;
use Halogen\Tags\TagNames;
use Halogen\Tags\Tags;
use Halogen\Testing\ResourceTester;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;
use Spatie\Tags\Tag;

final class TagsTest extends TestCase
{
    public function test_the_panels_boot(): void
    {
        $this->assertPanelBoots('admin');
        $this->assertPanelBoots('newsroom');
    }

    public function test_a_field_writes_its_own_type_and_creates_a_tag_for_whom_it_lets(): void
    {
        $role = $this->tag('admin', 'role');
        $this->actingAs(Member::named('Ada'));
        $this->meetups()->store(['title' => 'Rust Hanoi', 'topics' => [' Rust ']])->assertNotified(Status::Success);
        $meetup = Meetup::query()->sole();
        $meetup->attachTag($role);
        $rust = Tag::query()->where('type', 'topic')->sole();
        $this->assertSame('Rust', TagNames::of($rust));

        $this->actingAs(Member::named('Bao'));
        $this->meetups()->edit($meetup)->assertProp('record.topics', ['Rust']);
        foreach (['Go', 'admin', 'rust'] as $refused) {
            $this->meetups()->update($meetup, ['title' => $meetup->title, 'topics' => [$refused]])->assertInvalid('topics.0');
        }
        // A blank field takes its own type's off, and leaves the role.
        $this->meetups()->update($meetup, ['title' => $meetup->title, 'topics' => []])->assertNotified(Status::Success);
        $this->assertSame(['admin'], $this->carried($meetup));
        $this->assertSame(2, Tag::query()->count());
    }

    public function test_a_role_takes_new_tags_away(): void
    {
        $this->actingAs(Member::named('Cleo'));
        $this->meetups()->store(['title' => 'Rust Hanoi', 'topics' => ['Rust']])->assertInvalid('topics.0');
        $this->meetups()->store(['title' => 'Rust Hanoi', 'topics' => [TagNames::of($this->topic('Go'))]])->assertNotified(Status::Success);

        $this->get('/admin/meetups')->assertOk();
        $ofMeetups = array_filter(app(PanelAbilities::class)->all(), fn (PanelAbility $one): bool => $one->slug === 'meetups');
        $this->assertContains('TagPolicy::create', array_map(fn (PanelAbility $one): string => $one->ability->name, $ofMeetups));
    }

    public function test_a_name_that_the_type_has_is_no_new_tag(): void
    {
        $this->topic('Rust');
        $this->actingAs(Member::named('Ada'));

        $this->meetups()->store(['title' => 'Rust Hanoi', 'topics' => ['Rust', 'rust']])->assertNotified(Status::Success);

        $this->assertSame(1, Tag::query()->count());
        $this->assertSame(['Rust'], $this->carried(Meetup::query()->sole()));
    }

    public function test_the_log_shows_the_names_of_the_tags(): void
    {
        $meetup = $this->meetup('Rust Hanoi', $this->topic('Rust'));
        $this->topic('Go');
        $this->actingAs(Member::named('Bao'));

        $this->meetups()->update($meetup, ['title' => $meetup->title, 'topics' => ['Go']])->assertNotified(Status::Success);
        $changes = DB::table('halogen_activity_log')->latest('id')->value('changes');

        $this->assertIsString($changes);
        $this->assertStringContainsString('"Rust"', $changes);
        $this->assertStringContainsString('"Go"', $changes);
    }

    public function test_a_field_finds_its_types_tags_in_the_readers_language(): void
    {
        Tag::query()->create(['name' => ['en' => 'Rust', 'vi' => 'Rỉ sét'], 'type' => 'topic']);
        $this->topic('100% Go');
        $this->tag('Rusty admin', 'role');
        $this->actingAs(Member::named('Bao'));

        $this->meetups()->options('topics', 'rUS')->assertOk()->assertExactJson([['value' => 'Rust', 'label' => 'Rust']]);
        $this->meetups()->options('topics', '0%')->assertOk()->assertExactJson([['value' => '100% Go', 'label' => '100% Go']]);
        $this->meetups()->options('topics', '%_')->assertOk()->assertExactJson([]);
        $this->getJson('/admin/meetups/fields/topics/options?values[]=Rust&values[]=Rusty admin')->assertOk()->assertExactJson([['value' => 'Rust', 'label' => 'Rust']]);
        app()->setLocale('vi');
        $this->meetups()->options('topics', 'sét')->assertOk()->assertExactJson([['value' => 'Rỉ sét', 'label' => 'Rỉ sét']]);
        Tag::query()->create(['name' => ['vi' => 'Ảnh'], 'type' => 'topic']);
        $this->meetups()->options('topics', 'Ảnh')->assertOk()->assertExactJson([['value' => 'Ảnh', 'label' => 'Ảnh']]);
    }

    public function test_the_list_and_the_view_page_show_the_names(): void
    {
        $meetup = $this->meetup('Rust Hanoi', $this->topic('Rust'), $this->tag('admin', 'role'), $this->topic('Go'));
        $this->actingAs(Member::named('Bao'));

        $this->assertSame([(string) $meetup->id => ['topic_names' => ['Rust', 'Go']]], $this->loaded('meetups'));
        $this->meetups()->show($meetup)->assertProp('record.topic_names', ['Rust', 'Go']);
    }

    public function test_a_filter_keeps_the_meetups_with_any_or_every_chosen_topic(): void
    {
        [$rust, $go, $admin] = [$this->topic('Rust'), $this->topic('Go'), $this->tag('admin', 'role')];
        $one = $this->meetup('Rust Hanoi', $rust);
        $both = $this->meetup('Systems night', $rust, $go);
        $none = $this->meetup('Hiring fair', $admin);
        $this->actingAs(Member::named('Bao'));
        $list = fn (string $filter, Tag ...$tags) => $this->panel()->list('meetups?'.http_build_query(['filter' => [$filter => array_map(fn (Tag $tag): int => $tag->id, $tags)]]));

        $list('topics', $rust, $go)->assertCountTableRecords(2)->assertCanSeeTableRecords($one, $both);
        $list('every_topic', $rust, $go)->assertCountTableRecords(1)->assertCanSeeTableRecords($both);
        // A tag of another type is none of the filter's.
        $list('topics', $admin)->assertCountTableRecords(3)->assertCanSeeTableRecords($none);
    }

    public function test_a_page_renames_orders_and_deletes_the_tags_of_its_type(): void
    {
        [$rust, $go, $admin] = [$this->topic('Rust'), $this->topic('Go'), $this->tag('Rusty admin', 'role')];
        $label = $this->tag('Free', null);
        $meetup = $this->meetup('Rust Hanoi', $rust);
        $this->actingAs(Member::named('Ada'));

        $this->topics()->index()->assertProp('resource.pluralModelLabel', 'topics')->assertProp('resource.navigationLabel', 'Topics')->assertCountTableRecords(2)->assertCanSeeTableRecords($rust, $go);
        $this->assertSame([(string) $rust->id => ['records' => 1], (string) $go->id => ['records' => 0]], $this->loaded('topics'));
        $this->panel()->list('labels')->assertCountTableRecords(1)->assertCanSeeTableRecords($label);
        $this->panel()->list('topics?search=RUS')->assertCountTableRecords(1)->assertCanSeeTableRecords($rust);

        $this->topics()->callAction('rename-tag', $rust, ['names' => ['en' => 'Rust lang', 'vi' => 'Ngôn ngữ Rust', 'fr' => ' ']])->assertNotified(Status::Success);
        $this->assertSame(['en' => 'Rust lang', 'vi' => 'Ngôn ngữ Rust'], $rust->refresh()->getTranslations('name'));
        $this->assertSame('rust-lang', $rust->getTranslation('slug', 'en'));
        $this->topics()->callAction('rename-tag', $rust, ['names' => ['en' => 'Go']])->assertInvalid('names');
        $this->topics()->callAction('rename-tag', $rust, ['names' => ['en"' => 'Rust']])->assertInvalid('names');

        $this->topics()->reorder([$go, $rust]);
        $this->assertSame(['Go', 'Rust lang'], Tag::query()->where('type', 'topic')->ordered()->get()->map(TagNames::of(...))->all());

        $this->topics()->callAction('delete', $admin)->assertNotFound();
        $this->topics()->callAction('delete', $rust)->assertNotified(Status::Success);
        $this->assertModelMissing($rust);
        $this->assertSame([], $this->carried($meetup));
    }

    public function test_a_page_adds_a_tag_of_its_type(): void
    {
        $this->tag('Rust', 'role');
        $this->actingAs(Member::named('Ada'));

        $this->topics()->store(['tag_name' => ' Rust '])->assertNotified(Status::Success);
        $rust = Tag::query()->where('type', 'topic')->sole();
        $this->assertSame([['en' => 'Rust'], 'rust'], [$rust->getTranslations('name'), $rust->getTranslation('slug', 'en')]);
        $this->topics()->store(['tag_name' => 'Rust'])->assertInvalid('tag_name');
        $this->topics()->store(['tag_name' => ''])->assertInvalid('tag_name');
        $this->panel()->resource(LabelResource::class)->store(['tag_name' => 'Rust'])->assertNotified(Status::Success);
        $this->assertSame(1, Tag::query()->whereNull('type')->count());

        app()->setLocale('vi');
        $this->topics()->store(['tag_name' => 'Cộng đồng'])->assertNotified(Status::Success);
        $this->assertSame(['vi' => 'Cộng đồng'], Tag::query()->where('type', 'topic')->whereKeyNot($rust->id)->sole()->getTranslations('name'));
    }

    public function test_the_policy_of_the_tags_decides_who_opens_a_page(): void
    {
        $rust = $this->topic('Rust');
        $this->actingAs(Member::named('Bao'));

        $this->get('/admin/topics')->assertForbidden();
        $this->topics()->callAction('rename-tag', $rust, ['names' => ['en' => 'Rust lang']])->assertForbidden();
        $this->topics()->callAction('delete', $rust)->assertForbidden();
        $this->topics()->store(['tag_name' => 'Go'])->assertNotified(Status::Danger);
        $this->assertSame(1, Tag::query()->count());
        $this->assertSame('Rust', TagNames::of($rust->refresh()));
    }

    public function test_each_publication_keeps_its_own_topics_and_shares_the_languages(): void
    {
        [$forge, $anvil] = [Publication::query()->create(['name' => 'The Forge']), Publication::query()->create(['name' => 'The Anvil'])];
        $this->actingAs(Member::named('Ada'));
        $of = $this->of(...);

        $of($forge, MeetupResource::class)->store(['title' => 'Rust Hanoi', 'topics' => ['Rust'], 'languages' => ['Vietnamese']])->assertNotified(Status::Success);
        $rust = Tag::query()->where('type', 'topic:'.Publication::class.':'.$forge->id)->sole();

        $of($forge, TopicResource::class)->index()->assertCanSeeTableRecords($rust);
        $of($anvil, TopicResource::class)->index()->assertCountTableRecords(0);
        $of($anvil, TopicResource::class)->callAction('rename-tag', $rust, ['names' => ['en' => 'Taken']])->assertNotFound();
        $of($anvil, MeetupResource::class)->options('topics', 'Rust')->assertExactJson([]);
        $of($anvil, TopicResource::class)->store(['tag_name' => 'Go'])->assertNotified(Status::Success);
        $this->assertSame(1, Tag::query()->where('type', 'topic:'.Publication::class.':'.$anvil->id)->delete());
        $of($anvil, MeetupResource::class)->options('languages', 'Viet')->assertExactJson([['value' => 'Vietnamese', 'label' => 'Vietnamese']]);
        $of($anvil, MeetupResource::class)->store(['title' => 'Go Hanoi', 'topics' => ['Rust']])->assertNotified(Status::Success);
        $this->assertSame(1, Tag::query()->where('type', 'topic:'.Publication::class.':'.$anvil->id)->count());
        // A label has no type, so its tenant alone is its type.
        $this->tag('Free', Publication::class.':'.$anvil->id);
        $of($anvil, MeetupResource::class)->options('labels', 'Free')->assertJsonPath('0.value', 'Free');
        $of($forge, MeetupResource::class)->options('labels', 'Free')->assertExactJson([]);
    }

    public function test_a_copy_carries_the_tags_and_a_deleted_meetup_none(): void
    {
        $meetup = $this->meetup('Rust Hanoi', $this->topic('Rust'));
        $this->actingAs(Member::named('Bao'));

        $this->meetups()->callAction('replicate', $meetup)->assertNotified(Status::Success);
        $copy = Meetup::query()->whereKeyNot($meetup->id)->sole();
        $this->assertSame(['Rust'], $this->carried($copy));

        $this->meetups()->callAction('delete', $meetup)->assertNotified(Status::Success);
        $this->assertSame([$copy->id], DB::table('taggables')->pluck('taggable_id')->map(fn (mixed $id): int => (int) $id)->all());
    }

    public function test_an_import_reads_the_names_of_a_cell(): void
    {
        $this->topic('Rust');
        $file = "Title,Topics\nRust Hanoi,\"rust, Go,, Go, \"\"Tea, coffee\"\"\"\nQuiet night,\n";
        $this->actingAs(Member::named('Bao'));
        $this->meetups()->import($file);
        // Bao names no new topic, so the row that does is refused.
        $this->assertSame(['Quiet night'], Meetup::query()->pluck('title')->all());

        $this->actingAs(Member::named('Ada'));
        $this->meetups()->import($file);
        $this->assertSame(['Rust', 'Go', 'Tea, coffee'], $this->carried(Meetup::query()->where('title', 'Rust Hanoi')->sole()));
    }

    public function test_an_ai_client_writes_the_tags_as_the_user_may(): void
    {
        $rust = $this->topic('Rust');
        $token = app(AccessTokens::class)->create('admin', Member::named('Bao'), 'A script', Grant::make(...AiScope::cases()))->plainText;

        $this->panel()->mcp($token)->tool('create-record', ['resource' => 'meetups', 'values' => ['title' => 'Go Hanoi', 'topics' => ['Go']]])->assertJsonPath('result.isError', true);
        $this->assertSame(0, Meetup::query()->count());
        $this->panel()->mcp($token)->tool('create-record', ['resource' => 'meetups', 'values' => ['title' => 'Rust Hanoi', 'topics' => ['Rust']]])->assertJsonPath('result.isError', false);
        $this->assertSame(['Rust'], $this->carried(Meetup::query()->sole()));
    }

    public function test_a_field_refuses_a_model_that_carries_no_tags(): void
    {
        $field = Tags::ofType('topic');
        $field->input((new Columns(Publication::class))->input('topics'));

        $this->assertCount(1, $field->problems());
        $this->assertSame([], Tags::ofType('topic')->problems());
    }

    public function test_a_tag_without_a_name_in_the_users_language_stays_the_one_that_the_meetup_carries(): void
    {
        $community = Tag::query()->create(['name' => ['vi' => 'Cộng đồng'], 'type' => 'topic']);
        $meetup = $this->meetup('Rust Hanoi', $community, $this->topic('Rust'));
        $this->actingAs(Member::named('Bao'));

        $this->meetups()->edit($meetup)->assertProp('record.topics', ['Cộng đồng', 'Rust']);
        $this->meetups()->update($meetup, ['title' => $meetup->title, 'topics' => ['Cộng đồng']])->assertNotified(Status::Success);

        $this->assertSame(['Cộng đồng'], $this->carried($meetup));
        $this->assertSame(2, Tag::query()->count());
    }

    public function test_another_order_of_the_type_is_no_conflict(): void
    {
        $tags = Tags::ofType('topic');

        $this->assertSame($tags->version(['Go', 'Rust']), $tags->version(['Rust', 'Go']));
        $this->assertNotSame($tags->version(['Go']), $tags->version(['Rust']));
    }

    /** What the list's columns load after the page. */
    /** @param class-string<TopicResource|MeetupResource> $resource */
    private function of(Publication $publication, string $resource): ResourceTester
    {
        return $this->panel('newsroom', $publication)->resource($resource);
    }

    private function loaded(string $slug): mixed
    {
        $version = $this->panel()->get($slug)->version;

        return $this->getJson("/admin/{$slug}", ['X-Inertia' => 'true', 'X-Inertia-Version' => $version, 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates'])->json('props.lazyStates');
    }

    /** @return list<string> */
    private function carried(Meetup $meetup): array
    {
        return array_values($meetup->refresh()->tags()->get()->map(fn (Model $tag): string => $tag instanceof Tag ? TagNames::of($tag) : '')->all());
    }

    private function meetups(): ResourceTester
    {
        return $this->panel()->resource(MeetupResource::class);
    }

    private function topics(): ResourceTester
    {
        return $this->panel()->resource(TopicResource::class);
    }
}
