<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RecordPage;
use Illuminate\Database\Eloquent\Model;

/** @extends RecordPage<Course, Invite> */
final class OutlinePage extends RecordPage
{
    protected string $data = Invite::class;

    public function headerWidgets(): array
    {
        return [CourseFigures::make()->eager()->visibleFor('restore')];
    }

    public function form(Columns $invite): Form
    {
        return Form::make([TextInput::make($invite->title)]);
    }

    public function heading(Model $course, Input $invite): string
    {
        return "Outline of {$course->title}, as {$invite->title}";
    }

    public function mount(Model $course): Input
    {
        return new Invite(strtoupper($course->title), null);
    }
}
