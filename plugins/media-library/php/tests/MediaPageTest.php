<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\MediaLibrary\MediaResource;
use Halogen\Schema\Status;
use Halogen\Testing\ResourceTester;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Queue;
use Illuminate\Support\Facades\Storage;
use Spatie\MediaLibrary\Conversions\Jobs\PerformConversionsJob;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

final class MediaPageTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs(Member::named('Ada'));
    }

    private function media(): ResourceTester
    {
        return $this->panel('admin')->resource(MediaResource::class);
    }

    public function test_the_page_lists_every_collection_for_whom_the_policy_lets(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $photo = $this->photo($meetup, 'Boat');
        $paper = $this->photo($meetup, 'Contract', 'papers');
        $this->media()->index()->assertCanSeeTableRecords($photo, $paper)
            ->assertTableColumnState('collection_name', 'papers', $paper)->assertTableColumnState('conversions', ['thumb'], $photo);

        $this->flushSession();
        $this->actingAs(Member::named('Bao'));
        $this->get('/admin/media-library')->assertForbidden();
        $this->media()->callAction('delete', $photo)->assertForbidden();
        $this->get("/admin/media-library/{$photo->id}/actions/download-media")->assertNotFound();
        $this->flushSession();
        $this->actingAs(Member::named('Chi'));
        $this->media()->index()->assertCanSeeTableRecords($photo, $paper);
        foreach (['edit-media' => ['name' => 'Mine'], 'regenerate-conversions' => [], 'delete' => []] as $action => $input) {
            $this->media()->callAction($action, $photo, $input)->assertForbidden();
        }
        $this->assertSame(['Boat'], $this->names($meetup));
    }

    public function test_the_page_names_and_links_the_owner_for_whom_the_policy_lets(): void
    {
        [$open, $secret] = [Meetup::query()->create(['title' => 'Harbour night']), Meetup::query()->create(['title' => 'Secret night'])];
        [$boat, $crew] = [$this->photo($open, 'Boat'), $this->photo($secret, 'Crew')];
        $row = fn (Media $photo): array => (array) collect((array) $this->get('/admin/media-library')->assertOk()->inertiaProps('records.data'))->firstWhere('id', $photo->id);

        $this->assertSame(['Secret night', ['description' => 'meetup', 'url' => url("/admin/meetups/{$secret->id}/edit")]], [$row($crew)['owner'], $row($crew)['$cells']['owner']]);
        $this->flushSession();
        $this->actingAs(Member::named('Chi'));
        $this->assertSame(['Harbour night', ['description' => 'meetup', 'url' => url("/admin/meetups/{$open->id}")]], [$row($boat)['owner'], $row($boat)['$cells']['owner']]);
        $this->assertSame([Meetup::class, ['description' => (string) $secret->id]], [$row($crew)['owner'], $row($crew)['$cells']['owner']]);
    }

    public function test_the_filters_offer_what_the_media_have(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $photo = $this->photo($meetup, 'Boat');
        $paper = $meetup->addMedia(UploadedFile::fake()->createWithContent('notes.txt', 'Bring rope.'))->toMediaCollection('papers');
        $other = $meetup->addMedia(UploadedFile::fake()->createWithContent('raw.bin', random_bytes(64)))->toMediaCollection('papers');
        $list = fn (string $query) => $this->panel('admin')->list("media-library?{$query}");

        $list('filter[collection_name]=papers')->assertCanSeeTableRecords($paper, $other)->assertCountTableRecords(2);
        $list('filter[model_type]='.urlencode(Meetup::class))->assertCountTableRecords(3);
        $list('filter[kind]=image')->assertCanSeeTableRecords($photo)->assertCountTableRecords(1);
        $list('filter[kind]=document')->assertCanSeeTableRecords($paper)->assertCountTableRecords(1);
        $list('filter[kind]=other')->assertCanSeeTableRecords($other)->assertCountTableRecords(1);
        $list('search=notes')->assertCanSeeTableRecords($paper)->assertCountTableRecords(1);
    }

    public function test_a_media_is_edited_and_deleted_with_its_files(): void
    {
        $photo = $this->photo(Meetup::query()->create(['title' => 'Harbour night']), 'Boat');
        $this->media()->callAction('edit-media', $photo, ['name' => ''])->assertInvalid('name');
        $this->media()->callAction('edit-media', $photo, ['name' => 'The boat'])->assertNotified(Status::Success, 'The media is saved.');
        $this->assertSame(['The boat', 'Boat.png'], [$photo->refresh()->name, $photo->file_name]);

        $this->media()->callAction('delete', $photo)->assertValid();
        $this->assertModelMissing($photo);
        $this->assertSame([], Storage::disk('public')->allFiles());
    }

    public function test_the_page_edits_the_texts(): void
    {
        $photo = $this->photo(Meetup::query()->create(['title' => 'Harbour night']), 'Boat');
        $edit = fn (array $texts) => $this->media()->callAction('edit-media', $photo, ['name' => 'Boat', 'texts' => $texts]);
        $edit(['properties' => ['alt' => ['en' => 'A red boat'], 'credit' => 'Lan Phan'], 'decorative' => false])->assertValid();
        $this->assertSame(['alt' => ['en' => 'A red boat'], 'credit' => 'Lan Phan'], $photo->refresh()->custom_properties);
        $edit(['properties' => ['credit' => str_repeat('a', 256)]])->assertInvalid(['texts' => 'Credit of Boat is longer than 255 characters.']);
        $edit(['properties' => [], 'decorative' => true])->assertValid();
        $this->assertSame(['alt' => '', 'credit' => 'Lan Phan'], $photo->refresh()->custom_properties);
    }

    /** Each engine reads a path of its JSON in a way of its own. */
    public function test_the_list_finds_the_texts_and_the_images_without_one(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $with = function (string $name, array $properties) use ($meetup): Media {
            $photo = $this->photo($meetup, $name);
            $photo->forceFill(['custom_properties' => $properties])->save();

            return $photo;
        };
        $bare = $with('Bare', []);
        $null = $with('Null', ['alt' => null]);
        $decorative = $with('Decorative', ['alt' => '', 'credit' => 'Ảnh: Lan']);
        $half = $with('Half', ['alt' => ['en' => 'A red boat']]);
        $whole = $with('Whole', ['alt' => ['en' => 'A blue pier', 'vi' => 'Cầu tàu xanh'], 'credit' => 'Minh Trần']);
        $notes = $meetup->addMedia(UploadedFile::fake()->createWithContent('notes.txt', 'Bring rope.'))->toMediaCollection('papers');
        $list = fn (string $query) => $this->panel('admin')->list("media-library?{$query}");

        $list('filter[has_alternative_text]=0')->assertCanSeeTableRecords($bare, $null, $half)->assertCountTableRecords(3);
        $list('filter[has_alternative_text]=1')->assertCanSeeTableRecords($decorative, $whole)->assertCountTableRecords(2);
        foreach (['RED' => $half, 'blue' => $whole, 'cầu TÀU' => $whole, 'minh' => $whole, 'lan' => $decorative, 'notes' => $notes] as $search => $found) {
            $list('search='.urlencode($search))->assertCanSeeTableRecords($found)->assertCountTableRecords(1);
        }
        // The keys of the JSON aren't texts of it.
        $list('search=credit')->assertCountTableRecords(0);
    }

    public function test_an_original_downloads_and_its_conversions_regenerate_on_the_queue(): void
    {
        $photo = $this->photo(Meetup::query()->create(['title' => 'Harbour night']), 'Boat');
        $url = (string) $this->media()->callAction('download-media', $photo)->assertStatus(409)->headers->get('X-Inertia-Location');
        $this->panel('admin')->download($url)->assertOk()->assertDownload('Boat.png');

        Queue::fake();
        foreach ([1, 2, 3] as $ignored) {
            $this->media()->callAction('regenerate-conversions', $photo)->assertNotified(Status::Success, 'The conversions are on their way.');
        }
        Queue::assertPushed(PerformConversionsJob::class, 3);
        $this->media()->callAction('regenerate-conversions', $photo);
        Queue::assertPushed(PerformConversionsJob::class, 3);
    }
}
