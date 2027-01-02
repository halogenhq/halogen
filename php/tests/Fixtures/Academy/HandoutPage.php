<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RecordFormPage;

/**
 * A page of a lesson, which is itself under a course.
 *
 * @extends RecordFormPage<Lesson, Handout>
 */
final class HandoutPage extends RecordFormPage
{
    protected string $data = Handout::class;

    public function headerActions(): array
    {
        return [Finish::class];
    }

    public function form(Columns $handout): Form
    {
        return Form::make([
            TextInput::make($handout->title)->required(),
            FileUpload::make($handout->handout)->disk('local')->directory('handouts')->image()->maxSize(100)->nullable(),
        ]);
    }

    public function mount(Lesson $lesson): Handout
    {
        return new Handout($lesson->title, $lesson->handout);
    }

    public function submit(Lesson $lesson, Handout $handout): void
    {
        $lesson->update(['title' => $handout->title, 'handout' => $handout->handout]);
    }
}
