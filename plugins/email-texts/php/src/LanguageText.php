<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Mail\Mailable;
use Illuminate\Support\Carbon;

/**
 * An email's text in one language, as the panel lists and edits it.
 *
 * @property string $locale The language's tag, as `pt-BR`.
 * @property string $language The language's name.
 * @property string $subject
 * @property string $body
 * @property TextState $state
 * @property Carbon|null $updated_at When the team last changed the text, null for the default.
 * @property class-string<Mailable&HasEmailText> $email
 * @property string $version That of the team's text, 0 for the default.
 * @property string|null $notice Why the text isn't sent.
 * @property string $default_subject
 * @property string $default_body
 */
final class LanguageText extends Model
{
    /** @internal The team's text of the language, null for the default. */
    public ?StoredText $own = null;

    public $incrementing = false;

    public $timestamps = false;

    protected $primaryKey = 'locale';

    protected $keyType = 'string';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['state' => TextState::class, 'updated_at' => 'datetime'];
    }
}
