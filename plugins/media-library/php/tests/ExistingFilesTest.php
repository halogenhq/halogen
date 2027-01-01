<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Halogen\Testing\ResourceTester;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

final class ExistingFilesTest extends TestCase
{
    private const string GONE = 'The file is gone, or isn\'t one that you may choose.';

    private Meetup $harbour;

    private Meetup $pier;

    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs(Member::named('Ada'));
        $this->harbour = Meetup::query()->create(['title' => 'Harbour night']);
        $this->pier = Meetup::query()->create(['title' => 'Pier day']);
    }

    public function test_the_field_offers_the_files_that_the_collection_takes(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $contract = $this->photo($this->harbour, 'Contract', 'papers');
        $this->harbour->addMedia($this->file('notes.txt', 'plain text'))->preservingOriginal()->toMediaCollection('papers');
        $this->harbour->addMedia(UploadedFile::fake()->image('large.png'))->toMediaCollection('photos')->forceFill(['size' => 65 * 1024])->save();
        $this->photo($this->harbour, 'Sealed bid');

        $this->assertTrue($this->meetups()->create()->prop('resource.form.components.1.props.existing'));
        $this->assertFalse($this->meetups()->create()->prop('resource.form.components.3.props.existing'));
        $options = (array) $this->meetups()->options('photos')->assertOk()->json();
        $this->assertSame(['Contract', 'Boat'], array_column($options, 'label'));
        $this->assertSame(['value' => $boat->uuid, 'label' => 'Boat', 'description' => 'Boat.png', 'image' => $boat->getUrl('thumb')], $this->ordered($options[1]));
        // The disk is private, and so is the preview.
        $this->assertStringContainsString('signature=', $options[0]['image']);

        $this->assertSame(['Boat'], $this->found('BOA'));
        $this->assertSame(['Contract'], $this->found('contract.p'));
        $this->assertSame([], $this->found('%'));
        $contract->forceFill(['name' => 'Ảnh hợp đồng'])->save();
        $this->assertSame(['Ảnh hợp đồng'], $this->found('Ảnh'));
        $this->assertSame($contract->uuid, $this->meetups()->options('photos', 'contract', $this->pier)->json('0.value'));
        $this->meetups()->options('papers')->assertExactJson([]);
    }

    public function test_the_newest_that_the_user_may_choose_come_first(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $sealed = $this->photo($this->harbour, 'Sealed bid');
        foreach (range(1, 60) as $number) {
            $copy = $number % 6 === 0 ? $sealed->replicate() : $boat->replicate()->forceFill(['name' => "Boat {$number}"]);
            $copy->forceFill(['uuid' => (string) Str::uuid()])->save();
        }
        $found = array_column((array) $this->meetups()->options('photos')->assertOk()->json(), 'label');
        $this->assertCount(51, $found);
        $this->assertSame(['Boat 59', 'Boat'], [$found[0], $found[50]]);
    }

    public function test_who_may_not_see_the_media_library_chooses_none(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $this->actingAs(Member::named('Dan'));
        $this->assertFalse($this->meetups()->edit($this->pier)->prop('resource.form.components.1.props.existing'));
        $this->meetups()->options('photos', '', $this->pier)->assertOk()->assertExactJson([]);
        $this->save($this->copyOf($boat))->assertInvalid(['photos.0' => self::GONE]);
        $this->assertSame([], $this->names($this->pier));

        $this->actingAs(Member::named('Bao'));
        $this->meetups()->options('photos')->assertExactJson([]);
    }

    public function test_a_save_copies_the_file(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $boat->setCustomProperty('credit', 'Lan')->save();
        $crop = ['x' => 0, 'y' => 0, 'width' => 12, 'height' => 6];
        $this->save($this->copyOf($boat, ['name' => 'The boat', 'crop' => $crop]))->assertValid();

        $copy = $this->pier->getFirstMedia('photos');
        assert($copy instanceof Media);
        $this->assertSame(['The boat', 'Boat.png', 'image/png', 1, 'Lan'], [$copy->name, $copy->file_name, $copy->mime_type, $copy->order_column, $copy->getCustomProperty('credit')]);
        $this->assertNotSame($boat->uuid, $copy->uuid);
        $this->assertSame([20, 10], array_slice((array) getimagesize($copy->getPath('thumb')), 0, 2));
        $this->assertSame(['Boat', []], [$boat->refresh()->name, $boat->manipulations]);

        // A copy without a crop of its own keeps its source's.
        $this->save($this->kept($copy, ['crop' => $crop]), $this->copyOf($copy, ['name' => 'Again']))->assertValid();
        $this->assertSame([20, 10], array_slice((array) getimagesize((string) $this->pier->refresh()->getMedia('photos')[1]->getPath('thumb')), 0, 2));

        $boat->delete();
        $this->assertFileExists($copy->getPath());
        $this->assertFileExists($copy->getPath('thumb'));
    }

    public function test_a_file_that_the_field_doesnt_take_is_refused_at_its_place(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $sealed = $this->photo($this->harbour, 'Sealed bid');
        $notes = $this->harbour->addMedia($this->file('notes.txt', 'plain text'))->preservingOriginal()->toMediaCollection('papers');
        $large = $this->photo($this->harbour, 'Large');
        $large->forceFill(['size' => 65 * 1024])->save();

        $this->save($this->copyOf($boat), $this->copyOf($boat))->assertInvalid(['photos.1' => 'The file is chosen twice.']);
        $this->save($this->copyOf($boat), $this->copyOf($sealed))->assertInvalid(['photos.1' => self::GONE]);
        $this->save(['existing' => '5f0e6c2a-1c55-4a0e-9d1b-6f7e0d3b8c33', 'name' => 'None'])->assertInvalid(['photos.0' => self::GONE]);
        $this->save(['existing' => 'boat', 'name' => 'None'])->assertInvalid(['photos.0' => self::GONE]);
        $this->save($this->copyOf($notes))->assertInvalid(['photos.0' => 'The collection doesn\'t take this type of file.']);
        $this->save($this->copyOf($large))->assertInvalid(['photos.0' => 'The file is larger than the media library takes.']);
        $this->save($this->copyOf($boat, ['uuid' => $boat->uuid]))->assertInvalid(['photos.0' => 'The media isn\'t one of this record\'s collection.']);
        $this->save(...array_fill(0, 4, $this->copyOf($boat)))->assertInvalid(['photos' => 'The photos field holds at most 3 files.']);
        // The field of the papers offers none.
        $this->meetups()->update($this->pier, ['title' => 'Pier day', 'papers' => [$this->copyOf($boat)]])->assertInvalid(['papers.0' => self::GONE]);

        Storage::disk('public')->delete($boat->getPathRelativeToRoot());
        $this->save($this->copyOf($boat))->assertInvalid(['photos.0' => self::GONE]);
        $this->assertSame(0, $this->pier->media()->count());
    }

    public function test_a_save_takes_at_most_500_existing_files_in_one_field(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $save = fn (int $count): mixed => $this->meetups()->update($this->pier, ['title' => 'Pier day', 'papers' => array_fill(0, $count, $this->copyOf($boat))]);

        $save(501)->assertInvalid(['papers' => 'Choose at most 500 existing files.'])->assertValid('papers.0');
        $save(500)->assertInvalid(['papers.0' => self::GONE])->assertValid('papers');
        $this->assertSame(0, $this->pier->media()->count());
    }

    public function test_a_save_may_choose_the_file_that_it_takes_out(): void
    {
        $boat = $this->photo($this->pier, 'Boat');
        $this->save($this->copyOf($boat, ['name' => 'Boat again']))->assertValid();
        $this->assertSame(['Boat again'], $this->names($this->pier));
        $this->assertFileExists((string) $this->pier->refresh()->getFirstMedia('photos')?->getPath());

        $cover = $this->photo($this->harbour, 'Cover', 'cover');
        $this->photo($this->pier, 'Old cover', 'cover');
        $this->meetups()->update($this->pier, ['title' => 'Pier day', 'cover' => [$this->copyOf($cover)]])->assertValid();
        $this->assertSame([['Cover'], ['Cover']], [$this->names($this->pier, 'cover'), $this->names($this->harbour, 'cover')]);
    }

    public function test_a_save_that_fails_leaves_no_copy(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $old = $this->photo($this->pier, 'Old');
        $before = Storage::disk('public')->allFiles();
        $this->withExceptionHandling();
        rescue(fn () => $this->meetups()->update($this->pier, ['title' => 'Doomed', 'photos' => [$this->copyOf($boat), $this->copyOf($old)]]), report: false);
        $this->assertSame($before, Storage::disk('public')->allFiles());
        $this->assertSame(['Old'], $this->names($this->pier));
    }

    public function test_a_program_copies_a_file_under_the_same_rules(): void
    {
        $boat = $this->photo($this->harbour, 'Boat');
        $key = ['resource' => 'meetups', 'key' => (string) $this->pier->id];
        $update = function (string $name) use ($key, $boat) {
            $mcp = $this->panel('admin')->mcp(app(AccessTokens::class)->create('admin', Member::named($name), 'A script', Grant::make(...AiScope::cases()))->plainText);

            return $mcp->tool('update-record', [...$key, 'values' => ['photos' => [$this->copyOf($boat)]], 'version' => $mcp->tool('get-record', $key)->json('result.structuredContent.version')]);
        };
        $update('Dan')->assertJsonPath('result.isError', true);
        $this->assertSame([], $this->names($this->pier));
        $update('Ada')->assertJsonPath('result.isError', false);
        $this->assertSame(['Boat'], $this->names($this->pier));
    }

    private function meetups(): ResourceTester
    {
        return $this->panel('admin')->resource(MeetupResource::class);
    }

    /** @param array<string, mixed> ...$photos */
    private function save(array ...$photos): mixed
    {
        return $this->meetups()->update($this->pier, ['title' => 'Pier day', 'photos' => $photos]);
    }

    /**
     * @param  array<string, mixed>  $changes
     * @return array<string, mixed>
     */
    private function copyOf(Media $media, array $changes = []): array
    {
        return ['existing' => $media->uuid, 'name' => $media->name, ...$changes];
    }

    /** @return list<string> */
    private function found(string $search): array
    {
        return array_column((array) $this->meetups()->options('photos', $search)->json(), 'label');
    }

    /**
     * @param  array<string, mixed>  $option
     * @return array<string, mixed>
     */
    private function ordered(array $option): array
    {
        return array_replace(array_intersect_key(['value' => 0, 'label' => 0, 'description' => 0, 'image' => 0], $option), $option);
    }
}
