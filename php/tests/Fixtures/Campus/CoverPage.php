<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Notification;
use Halogen\RecordFormPage;
use Halogen\Tests\Fixtures\Academy\Course;
use Illuminate\Database\Eloquent\Model;

/** @extends RecordFormPage<Course, Cover> */
final class CoverPage extends RecordFormPage
{
    protected string $data = Cover::class;

    /** An intern may save the course, and not this. */
    public function ability(): string
    {
        return 'restore';
    }

    public function form(Columns $cover): Form
    {
        return Form::make([FileUpload::make($cover->cover)->disk('local')->directory('covers')->image()->maxSize(100)->nullable()]);
    }

    public function mount(Model $course): Input
    {
        return new Cover($course->cover);
    }

    public function submit(Model $course, Input $cover): ?Notification
    {
        $course->update(['cover' => $cover->cover]);

        return null;
    }
}
