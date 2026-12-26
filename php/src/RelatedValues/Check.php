<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Closure;
use Halogen\Http\Answers;
use Illuminate\Database\Eloquent\Model;

/** What a related value is checked for. */
final readonly class Check
{
    /**
     * @internal
     *
     * @param  string  $field  The field's name, which an error is under.
     * @param  bool  $creates  Whether the save creates the record.
     * @param  (Closure(string): ?Upload)|null  $uploads
     */
    public function __construct(public string $field, public bool $creates, private ?Closure $uploads = null) {}

    /**
     * The file that the token stands for, which the user uploaded for this field, or null for any other text. The upload
     * waits on for the save.
     */
    public function upload(string $token): ?Upload
    {
        return $this->uploads === null ? null : ($this->uploads)($token);
    }

    /**
     * Whether the user has the ability, as the panel checks its own: its `authorizeUsing()` answers first, then the policy.
     * Name it in the value's `abilities()` too.
     *
     * @param  class-string<Model>  $model
     */
    public function allows(string $ability, string $model): bool
    {
        return app(Answers::class)->inspect($ability, $model)->allowed();
    }
}
