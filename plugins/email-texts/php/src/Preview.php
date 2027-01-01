<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Contracts\View\Factory;
use Illuminate\Mail\Mailable;
use Illuminate\Support\Str;
use Illuminate\Support\Traits\Localizable;
use LogicException;
use Throwable;

/**
 * The sample email, which the element fills with the words of the open form.
 *
 * @internal
 */
final readonly class Preview
{
    use Localizable;

    public function __construct(private Composer $composer, private Factory $views) {}

    /** @return array{frame: string|null, values: object, subject: string, body: string} */
    public function of(LanguageText $text): array
    {
        [$frame, $values] = [null, []];
        try {
            [$frame, $values] = $this->withLocale($text->locale, fn (): array => $this->draw($text->email));
        } catch (Throwable $failure) {
            report($failure);
        }

        return ['frame' => $frame, 'values' => (object) $values, 'subject' => $text->subject, 'body' => $text->body];
    }

    /** @return array<string, mixed> */
    public static function props(): array
    {
        return [
            'subjectSlot' => Composer::SUBJECT_SLOT,
            'bodySlot' => Composer::BODY_SLOT,
            'labels' => [
                'subject' => __('Subject'),
                'width' => __('Width of the preview'),
                'desktop' => __('Desktop'),
                'phone' => __('Phone'),
                'failed' => __('The preview can\'t be drawn. The application\'s log says why.'),
            ],
        ];
    }

    /**
     * @param  class-string<Mailable&HasEmailText>  $email
     * @return array{string, array<string, array{html: string}|array{text: string}>}
     */
    private function draw(string $email): array
    {
        $sample = $email::sample();
        $declared = EmailText::of($email);
        $values = [];
        foreach (array_keys($declared->tags) as $tag) {
            $value = $sample->emailTagValue($tag);
            $values[$tag] = $value instanceof Htmlable ? ['html' => $value->toHtml()] : ['text' => (string) $value];
        }
        $frame = $this->composer->during(Purpose::Preview, [], fn (): string => $sample->render());
        if (! str_contains($frame, Composer::BODY_SLOT)) {
            throw new LogicException("{$email} shows no body".($declared->view === null ? ': use InteractsWithEmailText.' : " in its view [{$declared->view}]: write it with {{ \$body }}."));
        }

        return [$declared->view === null ? $this->themed($frame, $sample) : $frame, $values];
    }

    /** Laravel writes the theme into each element as it sends, and the element adds the words later. */
    private function themed(string $frame, Mailable $sample): string
    {
        $theme = $sample->theme ?: config()->string('mail.markdown.theme', 'default');
        $css = $this->views->first([Str::start($theme, 'mail.'), str_contains($theme, '::') ? $theme : "mail::themes.{$theme}"])->render();

        return Str::replaceFirst('</head>', "<style>{$css}</style></head>", $frame);
    }
}
