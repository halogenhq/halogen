<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Illuminate\Http\UploadedFile;

/** A select of records that have files, as the records of a shared library do. */
final class SelectTest extends TestCase
{
    public function test_the_selects_table_shows_the_thumbnails(): void
    {
        $this->actingAs(Member::named('Ada'));
        $meetup = Meetup::query()->create(['title' => 'Harbour night']);
        $boat = $this->photo($meetup, 'Boat');

        $this->getJson('/admin/talks/fields/meetup_id/table')->assertOk()
            ->assertJsonPath('records.data.0.photo_wall', [['url' => $boat->getUrl('thumb'), 'name' => 'Boat']])
            ->assertJsonPath('options.0.label', 'Harbour night');
    }

    public function test_the_selects_create_form_uploads_the_files(): void
    {
        $this->actingAs(Member::named('Ada'));
        $form = $this->getJson('/admin/talks/fields/meetup_id/option-form')->assertOk();
        $form->assertJsonPath('resource', 'meetups')->assertJsonPath('form.components.1.component', 'MediaUpload');

        $token = $this->upload('photos', UploadedFile::fake()->image('boat.png', 40, 30));
        $this->post('/admin/talks/fields/meetup_id/option-form', ['title' => 'Harbour night', 'photos' => [['upload' => $token, 'name' => 'Boat']]])
            ->assertSessionHasNoErrors()->assertRedirect();

        $meetup = Meetup::query()->sole();
        $this->assertSame(['Boat'], $meetup->getMedia('photos')->pluck('name')->all());
        $this->assertTrue($meetup->getFirstMedia('photos')?->hasGeneratedConversion('thumb'));
    }
}
