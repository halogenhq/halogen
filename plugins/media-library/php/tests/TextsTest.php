<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Halogen\Testing\PanelResponse;
use Halogen\Testing\ResourceTester;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\DB;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

final class TextsTest extends TestCase
{
    private const string FIELD = __DIR__.'/../resources/js/halogen/media-upload.schema.json';

    private Album $album;

    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs(Member::named('Ada'));
        $this->album = Album::query()->create(['title' => 'Harbour night']);
    }

    public function test_a_new_file_gets_its_texts(): void
    {
        $token = $this->token('photos');
        $this->save('photos', ['upload' => $token, 'name' => 'Boat', 'properties' => ['alt' => ' A red boat ', 'caption' => '', 'credit' => 'Lan Phan', 'owner' => 'nobody']])->assertValid();

        $boat = $this->only('photos');
        $this->assertSame(['alt' => 'A red boat', 'credit' => 'Lan Phan'], $boat->custom_properties);
        $page = $this->albums()->edit($this->album)->assertCustomProps('MediaUpload', self::FIELD);
        $item = (array) $page->prop('record.photos.0');
        $this->assertSame(['alt' => 'A red boat', 'caption' => null, 'credit' => 'Lan Phan', 'licence' => null], $item['properties']);
        $this->assertFalse($item['decorative']);
        $this->assertSame([], $page->prop('resource.form.components.1.props.languages'));
        $this->assertSame(['alt', 'caption', 'credit', 'licence'], array_column((array) $page->prop('resource.form.components.1.props.properties'), 'key'));
        $this->assertSame([['code' => 'en', 'label' => 'English'], ['code' => 'vi', 'label' => 'Vietnamese']], $page->prop('resource.form.components.2.props.languages'));
    }

    public function test_a_write_keeps_what_it_leaves_out_and_what_the_field_doesnt_declare(): void
    {
        $boat = $this->stored('photos', ['alt' => 'A red boat', 'credit' => 'Lan', 'focus' => ['x' => 1]]);
        $this->save('photos', $this->kept($boat))->assertValid();
        // MySQL reorders the keys of an object in a JSON column, which `assertEquals` leaves out of account.
        $this->assertEquals(['alt' => 'A red boat', 'credit' => 'Lan', 'focus' => ['x' => 1]], $boat->refresh()->custom_properties);
        $this->assertArrayNotHasKey('focus', (array) $this->albums()->edit($this->album)->prop('record.photos.0.properties'));

        $this->save('photos', $this->kept($boat, ['properties' => ['credit' => null, 'caption' => "At the pier\nin May", 'focus' => 'x']]))->assertValid();
        $this->assertEquals(['alt' => 'A red boat', 'focus' => ['x' => 1], 'caption' => "At the pier\nin May"], $boat->refresh()->custom_properties);
    }

    public function test_a_required_text_is_asked_of_every_image_that_isnt_decorative(): void
    {
        $boat = $this->stored('photos', []);
        $this->save('photos', $this->kept($boat))->assertInvalid(['photos.0' => 'Alternative text of Boat is required.']);
        $this->save('photos', $this->kept($boat, ['properties' => ['alt' => null], 'decorative' => true]))->assertValid();
        $this->assertSame(['alt' => ''], $boat->refresh()->custom_properties);
        $this->save('photos', $this->kept($boat))->assertValid();
        $this->assertTrue($this->albums()->edit($this->album)->prop('record.photos.0.decorative'));
        $this->albums()->show($this->album)->assertProp('record.photo_wall', [['name' => '', 'url' => $boat->getUrl()]]);

        $this->save('photos', $this->kept($boat, ['decorative' => false]))->assertInvalid(['photos.0' => 'Alternative text of Boat is required.']);
        $notes = $this->album->addMedia(UploadedFile::fake()->createWithContent('notes.txt', 'Bring rope.'))->usingName('Notes')->toMediaCollection('photos');
        $this->save('photos', $this->kept($notes))->assertValid();
        $this->assertArrayNotHasKey('alt', (array) $this->albums()->edit($this->album)->prop('record.photos.0.properties'));
    }

    public function test_a_text_that_the_field_doesnt_take_is_refused_at_its_place(): void
    {
        $boat = $this->stored('photos', ['alt' => 'A red boat', 'licence' => 'longer than the field takes']);
        $save = fn (array $changes) => $this->save('photos', $this->kept($boat, $changes));
        $save(['properties' => ['alt' => str_repeat('a', 256)]])->assertInvalid(['photos.0' => 'Alternative text of Boat is longer than 255 characters.']);
        $save(['properties' => ['alt' => ['en' => 'A boat']]])->assertInvalid(['photos.0' => 'The media\'s texts aren\'t valid.']);
        $save(['properties' => 'A boat'])->assertInvalid(['photos.0' => 'The media\'s texts aren\'t valid.']);
        $save(['properties' => ['licence' => 'longer than the field takes']])->assertValid();
        $save(['properties' => ['licence' => 'longer than the field takes it']])->assertInvalid(['photos.0' => 'Licence of Boat is longer than 10 characters.']);
    }

    public function test_a_property_in_another_shape_is_left_alone(): void
    {
        $shape = ['alt' => ['text' => 'A boat'], 'credit' => 'Lan'];
        $boat = $this->stored('photos', $shape);
        $this->assertSame(['caption' => null, 'credit' => 'Lan', 'licence' => null], $this->albums()->edit($this->album)->prop('record.photos.0.properties'));
        $this->save('photos', $this->kept($boat, ['properties' => ['alt' => 'Mine', 'credit' => 'Lan'], 'decorative' => true]))->assertValid();
        $this->assertSame($shape, $boat->refresh()->custom_properties);
        $this->albums()->show($this->album)->assertProp('record.photo_wall', [['name' => 'Boat', 'url' => $boat->getUrl(), 'caption' => 'Lan']]);
    }

    public function test_a_translatable_text_has_one_in_each_content_language(): void
    {
        $slide = $this->stored('slides', ['alt' => 'A red boat']);
        $this->assertSame(['alt' => ['en' => 'A red boat', 'vi' => null], 'photographer' => null], $this->albums()->edit($this->album)->prop('record.slides.0.properties'));

        $this->save('slides', $this->kept($slide, ['properties' => ['alt' => ['vi' => 'Thuyền đỏ', 'fr' => 'Un bateau']]]))->assertValid();
        $this->assertSame(['alt' => ['en' => 'A red boat', 'vi' => 'Thuyền đỏ']], $slide->refresh()->custom_properties);
        $this->assertSame('Thuyền đỏ', $slide->getCustomProperty('alt.vi'));
        $this->albums()->show($this->album)->assertProp('record.slide_wall.0.name', 'A red boat');

        $this->save('slides', $this->kept($slide, ['properties' => ['alt' => ['en' => null]]]))->assertInvalid(['slides.0' => 'Alternative text (English) of Boat is required.']);
        $slide->setCustomProperty('alt', ['en' => 'A red boat', 'fr' => 'Un bateau'])->save();
        $this->save('slides', $this->kept($slide, ['properties' => ['alt' => ['en' => 'A boat', 'vi' => null], 'photographer' => 'Lan']]))->assertValid();
        $this->assertEquals(['alt' => ['en' => 'A boat', 'fr' => 'Un bateau'], 'photographer' => 'Lan'], $slide->refresh()->custom_properties);
    }

    public function test_the_activity_log_says_which_text_or_crop_changed(): void
    {
        $boat = $this->stored('photos', ['alt' => 'A red boat']);
        $logged = fn (): mixed => json_decode((string) DB::table('halogen_activity_log')->latest('id')->value('changes'), true);

        $this->save('photos', $this->kept($boat, ['properties' => ['credit' => 'Lan Phan']]))->assertValid();
        $this->assertEquals([['field' => 'photos', 'old' => ['Boat'], 'new' => ['Boat (Credit: Lan Phan)']]], $logged());
        $this->save('photos', $this->kept($boat, ['decorative' => true]))->assertValid();
        $this->assertEquals([['field' => 'photos', 'old' => ['Boat (Alternative text: A red boat)'], 'new' => ['Boat (Alternative text: Decorative image)']]], $logged());
        $this->save('photos', $this->kept($boat, ['crop' => ['x' => 5, 'y' => 6, 'width' => 20, 'height' => 10]]))->assertValid();
        $this->assertEquals([['field' => 'photos', 'old' => ['Boat'], 'new' => ['Boat (Cropped: 20 × 10, 5, 6)']]], $logged());
    }

    public function test_an_existing_file_brings_its_texts(): void
    {
        $boat = $this->stored('photos', ['alt' => 'A red boat', 'credit' => 'Lan', 'focus' => 'left']);
        $options = (array) $this->albums()->options('photos', '', $this->album)->assertOk()->json();
        $this->assertSame(['mimeType' => 'image/png', 'properties' => ['alt' => 'A red boat', 'caption' => null, 'credit' => 'Lan', 'licence' => null], 'decorative' => false], $options[0]['props']);

        $this->save('photos', $this->kept($boat), ['existing' => $boat->uuid, 'name' => 'Again', 'properties' => ['credit' => 'Minh']])->assertValid();
        $this->assertEquals([['alt' => 'A red boat', 'credit' => 'Minh', 'focus' => 'left'], ['alt' => 'A red boat', 'credit' => 'Lan', 'focus' => 'left']], [
            $this->album->refresh()->getMedia('photos')[1]->custom_properties, $boat->refresh()->custom_properties,
        ]);
    }

    public function test_a_change_of_a_text_is_a_newer_version(): void
    {
        $boat = $this->stored('photos', ['alt' => 'A red boat']);
        $version = $this->albums()->edit($this->album)->prop('record.$version');
        $this->assertIsString($version);
        $boat->setCustomProperty('credit', 'Lan')->save();
        $this->assertNotSame($version, $this->albums()->edit($this->album)->prop('record.$version'));
    }

    public function test_a_program_reads_and_writes_the_texts(): void
    {
        $boat = $this->stored('photos', ['alt' => 'A red boat']);
        $mcp = $this->panel('admin')->mcp(app(AccessTokens::class)->create('admin', Member::named('Ada'), 'A script', Grant::make(...AiScope::cases()))->plainText);
        $key = ['resource' => 'albums', 'key' => (string) $this->album->id];
        $read = $mcp->tool('get-record', $key)->assertJsonPath('result.structuredContent.attributes.photo_wall.0.name', 'A red boat');
        $mcp->tool('update-record', [...$key, 'values' => ['photos' => [$this->kept($boat, ['properties' => ['credit' => 'Lan']])]], 'version' => $read->json('result.structuredContent.version')])->assertJsonPath('result.isError', false);
        $this->assertSame(['alt' => 'A red boat', 'credit' => 'Lan'], $boat->refresh()->custom_properties);
    }

    private function albums(): ResourceTester
    {
        return $this->panel('admin')->resource(AlbumResource::class);
    }

    /** @param array<string, mixed> ...$items */
    private function save(string $field, array ...$items): PanelResponse
    {
        return $this->albums()->update($this->album, ['title' => $this->album->title, $field => $items]);
    }

    /** @param array<string, mixed> $properties */
    private function stored(string $collection, array $properties): Media
    {
        return $this->album->addMedia(UploadedFile::fake()->image('boat.png', 40, 30))->usingName('Boat')->withCustomProperties($properties)->toMediaCollection($collection);
    }

    private function only(string $collection): Media
    {
        return $this->album->refresh()->getMedia($collection)->sole();
    }

    private function token(string $field): string
    {
        return (string) $this->post("/admin/uploads?resource=albums&field={$field}&record={$this->album->id}", ['file' => UploadedFile::fake()->image('boat.png', 40, 30)], ['Accept' => 'application/json'])->assertOk()->json('token');
    }
}
