<?php

declare(strict_types=1);

namespace Halogen\EmailTexts\Tests;

use Halogen\EmailTexts\DefaultText;
use Halogen\EmailTexts\EmailText;
use Halogen\EmailTexts\HasEmailText;
use Halogen\EmailTexts\InteractsWithEmailText;
use Illuminate\Mail\Mailable;
use RuntimeException;

/** An email without tags, whose sample fails. */
final class Broken extends Mailable implements HasEmailText
{
    use InteractsWithEmailText;

    public static function emailText(EmailText $text): EmailText
    {
        return $text->name('broken')->label('Broken')->defaultUsing(fn (): DefaultText => new DefaultText('Broken', '<p>Broken</p>'));
    }

    public static function sample(): static
    {
        throw new RuntimeException('no sample');
    }

    public function emailTagValue(string $tag): null
    {
        return null;
    }
}
