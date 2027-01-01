<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Database\Eloquent\Model;

/** A mailable whose subject and body the team words in the panel. It uses `InteractsWithEmailText`. */
interface HasEmailText
{
    /** The email's name, its tags and the text that goes out until the team changes it. */
    public static function emailText(EmailText $text): EmailText;

    /** An email with made-up values, for the preview and the test. Name no customer: whoever may see the texts sees the values. */
    public static function sample(): static;

    /** What the tag reads in this email: text, which the body escapes, or HTML of your own for one that `htmlTags()` names. */
    public function emailTagValue(string $tag): string|Htmlable|null;

    /** The tenant, or its key, whose texts the email reads first. */
    public function emailTextTenant(): Model|int|string|null;
}
