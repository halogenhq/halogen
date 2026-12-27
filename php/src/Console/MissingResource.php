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
        $name = str_replace('\\', '/', Str::chopStart($model, app()->getNamespace().'Models\\'));

        return "php artisan make:halogen-resource {$name}".($panel === 'admin' ? '' : " --panel={$panel}");
    }
}
