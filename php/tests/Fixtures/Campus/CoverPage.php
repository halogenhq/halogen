<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\RecordFormPage;
use Halogen\Tests\Fixtures\Academy\Course;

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

    public function mount(Course $course): Cover
    {
        return new Cover($course->cover);
    }

    public function submit(Course $course, Cover $cover): void
    {
        $course->update(['cover' => $cover->cover]);
    }
}
