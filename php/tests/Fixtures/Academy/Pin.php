<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Model, NoInput> */
class Pin extends Action
{
    protected string $model = Model::class;

    /** @var list<string> */
    public static array $pinned = [];

    /**
     * @param  Collection<int, Course>  $courses
     * @return array<int, int>
     */
    public static function lettersOf(Collection $courses): array
    {
        return $courses->mapWithKeys(fn (Course $course): array => [$course->id => strlen($course->title)])->all();
    }

    public static function titleOf(Model $record): string
    {
        $title = $record->getAttribute('title');

        return is_string($title) ? $title : '';
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        self::$pinned[] = class_basename($this->model()).' '.self::titleOf($record);

        return ActionResult::success('Pinned.');
    }
}
