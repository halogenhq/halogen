<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RecordFormPage;
use Halogen\Tests\Fixtures\Newsroom\Publication;

/** @extends RecordFormPage<Course, Invite> */
final class InvitePage extends RecordFormPage
{
    protected string $data = Invite::class;

    /** An intern may open the course, and not this. */
    public function ability(): string
    {
        return 'restore';
    }

    public function form(Columns $invite): Form
    {
        return Form::make([
            TextInput::make($invite->title)->required(),
            TextInput::make($invite->invite_code)->nullable()->uniqueIn((new Columns(Course::class))->invite_code),
        ]);
    }

    public function mount(Course $course): Invite
    {
        return new Invite($course->title, $course->invite_code);
    }

    public function submit(Course $course, Invite $invite): void
    {
        // A host's mistake, which the panel refuses.
        $moved = $invite->invite_code === 'anvil' ? ['publication_id' => Publication::query()->where('slug', 'anvil')->sole()->id] : [];
        $course->forceFill(['title' => $invite->title, 'invite_code' => $invite->invite_code, ...$moved])->saveOrFail();
    }
}
