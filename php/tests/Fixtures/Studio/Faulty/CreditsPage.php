<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Faulty;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RecordFormPage;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;

/** @extends RecordFormPage<Post, ReleaseData> */
final class CreditsPage extends RecordFormPage
{
    protected string $data = ReleaseData::class;

    public function form(Columns $release): Form
    {
        return Form::make([TextInput::make($release->notes)]);
    }

    public function mount(User $user): ReleaseData
    {
        return new ReleaseData(notes: $user->name);
    }

    public function heading(Post $post, ReleaseData $release, string $byline): string
    {
        return "{$post->title} {$release->notes} {$byline}";
    }
}
