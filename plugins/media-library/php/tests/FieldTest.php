<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Halogen\Schema\Status;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Inertia\Testing\AssertableInertia;

final class FieldTest extends TestCase
{
    private const string FIELD = __DIR__.'/../resources/js/halogen/media-upload.schema.json';

    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs(Member::named('Ada'));
    }

    public function test_the_field_uploads_with_a_new_record(): void
    {
        $crop = ['x' => 5, 'y' => 6, 'width' => 20, 'height' => 10];
        $this->panel('admin')->resource(MeetupResource::class)->store(['title' => 'Harbour night', 'photos' => [
            ['upload' => $this->upload('photos', UploadedFile::fake()->image('boat.png', 40, 30)), 'name' => 'The boat', 'crop' => $crop],
            ['upload' => $this->upload('photos', UploadedFile::fake()->image('pier.jpg', 40, 30)), 'name' => 'The pier'],
        ]])->assertValid();

        $meetup = Meetup::query()->sole();
        [$boat, $pier] = $meetup->getMedia('photos')->all();
        $this->assertSame(['The boat', 'boat.png', 'image/png', 1], [$boat->name, $boat->file_name, $boat->mime_type, $boat->order_column]);
        $this->assertSame([20, 10], array_slice((array) getimagesize($boat->getPath('thumb')), 0, 2));
        $this->assertSame([40, 30], array_slice((array) getimagesize($boat->getPath()), 0, 2));
        $this->assertSame('The pier', $pier->name);
        $this->assertSame([], Storage::disk('local')->allFiles());

        $photos = $this->panel('admin')->resource(MeetupResource::class)->edit($meetup)->assertCustomProps('MediaUpload', self::FIELD)->prop('record.photos');
        $this->assertEquals(['uuid' => $boat->uuid, 'name' => 'The boat', 'fileName' => 'boat.png', 'mimeType' => 'image/png', 'size' => $boat->size, 'url' => $boat->getUrl('thumb'), 'original' => $boat->getUrl(), 'crop' => $crop], $photos[0]);
        $this->assertArrayNotHasKey('crop', $photos[1]);
    }

    public function test_an_edit_reorders_renames_crops_and_deletes(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        [$one, $two, $three] = [$this->photo($meetup, 'One'), $this->photo($meetup, 'Two'), $this->photo($meetup, 'Three')];
        $gone = $three->getPath();
        $resource = $this->panel('admin')->resource(MeetupResource::class);
        $resource->update($meetup, ['title' => $meetup->title, 'photos' => [$this->kept($two, ['crop' => ['x' => 0, 'y' => 0, 'width' => 12, 'height' => 6]]), $this->kept($one, ['name' => 'First'])]])->assertValid();

        $this->assertSame(['Two', 'First'], $this->names($meetup));
        $this->assertSame([20, 10], array_slice((array) getimagesize($two->refresh()->getPath('thumb')), 0, 2));
        $this->assertFileDoesNotExist($gone);

        $resource->update($meetup, ['title' => $meetup->title, 'photos' => [$this->kept($two), $this->kept($one, ['name' => 'First'])]])->assertValid();
        $this->assertSame([20, 15], array_slice((array) getimagesize($two->refresh()->getPath('thumb')), 0, 2));
    }

    public function test_a_media_that_isnt_the_records_is_refused_at_its_place(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $own = $this->photo($meetup, 'Own');
        $foreign = $this->photo(Meetup::query()->create(['title' => 'Another']), 'Foreign');
        $paper = $this->photo($meetup, 'Paper', 'papers');
        $not = 'The media isn\'t one of this record\'s collection.';
        $update = fn (array ...$photos) => $this->panel('admin')->resource(MeetupResource::class)->update($meetup, ['title' => $meetup->title, 'photos' => $photos]);

        $update($this->kept($own), $this->kept($foreign))->assertInvalid(['photos.1' => $not]);
        $update($this->kept($paper))->assertInvalid(['photos.0' => $not]);
        $update($this->kept($own), $this->kept($own))->assertInvalid(['photos.1' => $not]);
        $update(['name' => 'Neither'])->assertInvalid(['photos.0' => $not]);
        $update($this->kept($own, ['upload' => 'a-token']))->assertInvalid(['photos.0' => $not]);
        $update(['upload' => 'a-token', 'name' => 'Gone'])->assertInvalid(['photos.0' => 'The file\'s upload is gone. Upload it again.']);
        $update($this->kept($own, ['name' => ' ']))->assertInvalid(['photos.0' => 'Give the media a name.']);
        $update($this->kept($own, ['name' => str_repeat('a', 256)]))->assertInvalid(['photos.0' => 'The media\'s name is longer than 255 characters.']);
        $update($this->kept($own, ['crop' => ['x' => 0, 'y' => 0, 'width' => 0, 'height' => 5]]))->assertInvalid(['photos.0' => 'The crop has no width or no height.']);
        $this->assertSame(['Own'], $this->names($meetup));
        $this->assertSame(['Paper'], $this->names($meetup, 'papers'));
    }

    public function test_the_limit_counts_the_kept_media_and_the_new_files(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $kept = [$this->kept($this->photo($meetup, 'One')), $this->kept($this->photo($meetup, 'Two'))];
        $new = fn (string $field = 'photos'): array => ['upload' => $this->upload($field, UploadedFile::fake()->image('new.png', 40, 30)), 'name' => 'New'];
        $resource = $this->panel('admin')->resource(MeetupResource::class);

        $resource->update($meetup, ['title' => $meetup->title, 'photos' => [...$kept, $new(), $new()]])->assertInvalid(['photos' => 'The photos field holds at most 3 files.']);
        $resource->update($meetup, ['title' => $meetup->title, 'cover' => [$new('cover'), $new('cover')]])->assertInvalid(['cover' => 'The cover field holds at most one file.']);
        $resource->update($meetup, ['title' => $meetup->title, 'photos' => [...$kept, $new()], 'cover' => [$new('cover')]])->assertValid();
        $resource->update($meetup, ['title' => $meetup->title, 'cover' => [[...$new('cover'), 'name' => 'Newer']]])->assertValid();
        $this->assertSame([['One', 'Two', 'New'], ['Newer']], [$this->names($meetup), $this->names($meetup, 'cover')]);
    }

    public function test_an_upload_keeps_to_the_collections_types_and_the_fields_size(): void
    {
        $send = fn (UploadedFile $file) => $this->post('/admin/uploads?resource=meetups&field=photos', ['file' => $file], ['Accept' => 'application/json']);
        $send($this->file('notes.png', 'plain text'))->assertUnprocessable();
        $send(UploadedFile::fake()->image('large.png')->size(65))->assertUnprocessable();
        $this->panel('admin')->resource(MeetupResource::class)->create()->assertCustomProps('MediaUpload', self::FIELD);

        $token = $this->upload('papers', $this->file('shell.php', '<?php echo 1;'));
        $this->panel('admin')->resource(MeetupResource::class)->store(['title' => 'Harbour night', 'papers' => [['upload' => $token, 'name' => 'Shell']]])
            ->assertInvalid(['papers.0' => 'The file\'s name isn\'t one that the collection takes.']);
        $this->assertSame(0, Meetup::query()->count());
    }

    public function test_an_image_that_calls_itself_a_page_is_stored_as_an_image(): void
    {
        $token = $this->upload('photos', $this->file('page.html', (string) UploadedFile::fake()->image('a.png', 40, 30)->getContent()));
        $this->panel('admin')->resource(MeetupResource::class)->store(['title' => 'Harbour night', 'photos' => [['upload' => $token, 'name' => 'Page']]])->assertValid();
        $this->assertSame('page.png', Meetup::query()->sole()->getFirstMedia('photos')?->file_name);
    }

    public function test_a_save_that_fails_leaves_no_new_file_and_loses_no_old_one(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $old = $this->photo($meetup, 'Old');
        $before = Storage::disk('public')->allFiles();
        $new = ['upload' => $this->upload('photos', UploadedFile::fake()->image('new.png', 40, 30)), 'name' => 'New'];
        $resource = $this->panel('admin')->resource(MeetupResource::class);

        $this->withExceptionHandling();
        rescue(fn () => $resource->update($meetup, ['title' => 'Doomed', 'photos' => [$new]]), report: false);
        $this->assertSame($before, Storage::disk('public')->allFiles());
        $this->assertSame(['Old'], $this->names($meetup));

        Meetup::$isBroken = true;
        rescue(fn () => $resource->update($meetup, ['title' => 'Harbour night', 'photos' => [$this->kept($old), $new]]), report: false);
        $this->assertSame($before, Storage::disk('public')->allFiles());
        Meetup::$isBroken = false;
        $this->assertSame(['Old'], $this->names($meetup));

        $resource->update($meetup, ['title' => $meetup->title, 'photos' => [$new]])->assertValid();
        $this->assertSame(['New'], $this->names($meetup));
        $this->assertFileDoesNotExist($old->getPath());
    }

    public function test_a_copy_has_files_of_its_own(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $photo = $this->photo($meetup, 'Boat');
        $this->photo($meetup, 'Pier');
        $this->panel('admin')->resource(MeetupResource::class)->callAction('replicate', $meetup)->assertValid();

        $copy = Meetup::query()->latest('id')->firstOrFail();
        $this->assertNotSame($meetup->id, $copy->id);
        $this->assertSame(['Boat', 'Pier'], $this->names($copy));
        $photo->delete();
        $this->assertFileExists((string) $copy->getFirstMedia('photos')?->getPath('thumb'));
    }

    public function test_who_may_not_update_the_record_changes_none_of_its_media(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $this->photo($meetup, 'Boat');
        $this->actingAs(Member::named('Bao'));
        $this->panel('admin')->resource(MeetupResource::class)->update($meetup, ['title' => $meetup->title, 'photos' => []])->assertNotified(Status::Danger);
        $this->post('/admin/uploads?resource=meetups&field=photos', ['file' => UploadedFile::fake()->image('a.png')], ['Accept' => 'application/json'])->assertForbidden();
        $this->assertSame(['Boat'], $this->names($meetup));
    }

    public function test_a_private_files_links_are_signed_and_expire(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $this->photo($meetup, 'Contract', 'papers');
        $meetup->addMediaFromString('<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"/>')->usingFileName('logo.svg')->usingName('Logo')->toMediaCollection('papers');
        $resource = $this->panel('admin')->resource(MeetupResource::class);
        $page = $resource->edit($meetup);
        [$contract, $logo] = (array) $page->prop('record.papers');
        $this->assertStringContainsString('signature=', $contract['url']);
        $this->assertStringContainsString('signature=', $contract['original']);
        $this->assertArrayNotHasKey('original', $logo);

        auth()->logout();
        $this->flushSession();
        $this->get($contract['url'])->assertOk();
        $this->get(Str::before($contract['url'], '?'))->assertForbidden();
        $this->travel(31)->minutes();
        $this->get($contract['url'])->assertForbidden();

        $version = $page->prop('record.$version');
        $this->assertIsString($version);
        // The links differ from those that the form was opened with, and nothing else does.
        $this->actingAs(Member::named('Ada'));
        $resource->update($meetup, ['title' => 'Harbour day', 'papers' => [$contract, $logo]], $version)->assertValid();
        $this->assertSame('Harbour day', $meetup->refresh()->title);
        $this->assertSame(['Contract', 'Logo'], $this->names($meetup, 'papers'));
    }

    public function test_the_list_loads_the_images_of_its_page_with_one_query(): void
    {
        foreach (['Harbour night', 'Pier day', 'Empty'] as $title) {
            $meetups[$title] = Meetup::query()->create(['title' => $title]);
        }
        foreach (['One', 'Two', 'Three'] as $name) {
            $this->photo($meetups['Harbour night'], $name);
        }
        $this->photo($meetups['Pier day'], 'Pier');
        $queries = 0;
        DB::listen(function ($query) use (&$queries): void {
            $queries += str_contains($query->sql, 'media') ? 1 : 0;
        });
        $lazy = [];
        config(['inertia.testing.ensure_pages_exist' => false]);
        $this->actingAs(Member::named('Ada'))->get('/admin/meetups')->assertInertia(function (AssertableInertia $page) use (&$lazy, &$queries): void {
            $queries = 0;
            $page->reloadOnly('lazyStates', function (AssertableInertia $loaded) use (&$lazy): void {
                $lazy = (array) $loaded->toArray()['props']['lazyStates'];
            })->etc();
        });
        $this->assertSame(1, $queries);
        $wall = fn (string $title): array => array_column((array) data_get($lazy, "{$meetups[$title]->id}.photo_wall"), 'name');
        $this->assertSame([['One', 'Two', 'Three'], ['Pier'], []], [$wall('Harbour night'), $wall('Pier day'), $wall('Empty')]);
    }

    public function test_the_view_page_shows_the_images(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $photo = $this->photo($meetup, 'Boat');
        $this->panel('admin')->resource(MeetupResource::class)->show($meetup)->assertProp('record.photo_wall', [['name' => 'Boat', 'url' => $photo->getUrl('thumb')]]);
    }

    public function test_a_program_reads_renames_and_deletes_the_media(): void
    {
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $photo = $this->photo($meetup, 'Boat');
        $foreign = $this->photo(Meetup::query()->create(['title' => 'Another']), 'Foreign');
        $token = app(AccessTokens::class)->create('admin', Member::named('Ada'), 'A script', Grant::make(...AiScope::cases()))->plainText;
        $mcp = $this->panel('admin')->mcp($token);
        $key = ['resource' => 'meetups', 'key' => (string) $meetup->id];
        $update = fn (array $photos) => $mcp->tool('update-record', [...$key, 'values' => ['photos' => $photos], 'version' => $mcp->tool('get-record', $key)->json('result.structuredContent.version')]);

        $update([$this->kept($foreign)])->assertJsonPath('result.isError', true);
        $this->assertSame(['Boat'], $this->names($meetup));
        $update([$this->kept($photo, ['name' => 'The boat'])])->assertJsonPath('result.isError', false);
        $this->assertSame(['The boat'], $this->names($meetup));
        $update([]);
        $this->assertSame([], $this->names($meetup));
        $this->assertFileDoesNotExist($photo->getPath());
    }

    public function test_the_field_speaks_the_panels_locale(): void
    {
        app()->setLocale('vi');
        $labels = $this->panel('admin')->resource(MeetupResource::class)->create()->prop('resource.form.components.1.props.labels');
        $this->assertSame('Bỏ :name', $labels['remove']);
        $words = json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true);
        $this->assertSame([], array_diff($labels, $words));
    }
}
