<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** @internal */
final class MissingResource
{
    /**
     * The command that writes a resource of the model.
     *
     * @param  class-string<Model>  $model
     */
    public static function command(string $model, string $panel): string
    {
        return 'php artisan make:halogen-resource '.self::name($model).($panel === 'admin' ? '' : " --panel={$panel}");
    }

    /**
     * What a generator takes for the model.
     *
     * @param  class-string<Model>  $model
     */
    public static function name(string $model): string
    {
        return str_replace('\\', '/', Str::chopStart($model, app()->getNamespace().'Models\\'));
    }
}
