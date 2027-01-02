<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\ActionGroup;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RecordPage;

/** @extends RecordPage<Course, Invite> */
class OutlinePage extends RecordPage
{
    protected string $data = Invite::class;

    public function headerActions(): array
    {
        return [
            EditAction::make(),
            ActionGroup::make([Pin::class, Close::class])->label('More'),
            Announce::class,
            UrlAction::make('Read')->urlUsing(fn (Course $course): string => "https://example.com/courses/{$course->id}"),
        ];
    }

    public function headerWidgets(): array
    {
        return [CourseFigures::make()->eager()->visibleFor('restore')];
    }

    public function form(Columns $invite): Form
    {
        return Form::make([TextInput::make($invite->title)]);
    }

    public function heading(Course $course, Invite $invite): string
    {
        return "Outline of {$course->title}, as {$invite->title}";
    }

    public function mount(Course $course): Invite
    {
        return new Invite(strtoupper($course->title), null);
    }
}
