<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Closure;
use Halogen\RichContent\MergeTags;
use Halogen\RichContent\RichContentRenderer;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Support\HtmlString;
use Illuminate\Support\Str;
use Illuminate\Support\Traits\Localizable;
use LogicException;

/**
 * Words an email: what the team wrote, over the code's default, with the value of each tag in its place.
 *
 * @internal
 */
#[Scoped]
final class Composer
{
    use Localizable;

    /** Where the preview's element writes the draft into the email. */
    public const string SUBJECT_SLOT = 'halogen-email-subject';

    public const string BODY_SLOT = '<!--halogen-email-body-->';

    private Purpose $purpose = Purpose::Send;

    /** @var list<string> Whose texts a test reads. */
    private array $scopes = [];

    /** @var array<string, true> */
    private array $reported = [];

    public function __construct(private readonly StoredTexts $texts) {}

    /**
     * @template TResult
     *
     * @param  list<string>  $scopes
     * @param  Closure(): TResult  $render
     * @return TResult
     */
    public function during(Purpose $purpose, array $scopes, Closure $render): mixed
    {
        $before = [$this->purpose, $this->scopes];
        [$this->purpose, $this->scopes] = [$purpose, $scopes];
        try {
            return $render();
        } finally {
            [$this->purpose, $this->scopes] = $before;
        }
    }

    public function subject(HasEmailText $email): string
    {
        if ($this->purpose === Purpose::Preview) {
            return self::SUBJECT_SLOT;
        }
        $filled = MergeTags::fill($this->wording($email)->subject, function (string $tag) use ($email): string {
            $value = $email->emailTagValue($tag);

            return $value instanceof Htmlable
                ? throw new LogicException($email::class." gives the HTML of [{$tag}] to its subject: name it in htmlTags().")
                : (string) $value;
        });
        // A header is one line.
        $subject = Str::squish($filled);

        return $this->purpose === Purpose::Test ? '['.__('Test').'] '.$subject : $subject;
    }

    public function content(HasEmailText $email): Content
    {
        /** @var view-string|null $view */
        $view = EmailText::of($email::class)->view;
        $body = $this->purpose === Purpose::Preview ? self::BODY_SLOT : $this->body($email);

        return new Content(
            view: $view,
            text: 'halogen-email-texts::text',
            markdown: $view === null ? 'halogen-email-texts::message' : null,
            with: ['subject' => $this->subject($email), 'body' => new HtmlString(self::withoutBlankLines($body)), 'text' => PlainText::of($body)],
        );
    }

    private function body(HasEmailText $email): string
    {
        $blocks = [];
        $filled = RichContentRenderer::make()->mergeTagsUsing(function (string $tag) use ($email, &$blocks): string {
            $value = $email->emailTagValue($tag);
            if (! $value instanceof Htmlable) {
                return (string) $value;
            }
            // Private use, which no one types and nothing escapes.
            $place = "\u{E000}".count($blocks)."\u{E001}";
            $blocks[$place] = $value->toHtml();

            return $place;
        })->toHtml($this->wording($email)->body)->toHtml();
        // A paragraph holds no table, which a button is, so one that holds the tag alone gives way to it.
        $alone = array_combine(array_map(fn (string $place): string => "<p>{$place}</p>", array_keys($blocks)), $blocks);

        return strtr($filled, [...$alone, ...$blocks]);
    }

    /** The words that go out in the current language, after a report of each text that is passed over. */
    private function wording(HasEmailText $email): Wording
    {
        $text = EmailText::of($email::class);
        $changed = [];
        foreach ($this->purpose === Purpose::Test ? $this->scopes : $this->scopesOf($email) as $scope) {
            $changed = [...$changed, ...$this->texts->of($scope, $text->name)];
        }

        return $this->outgoing($text, $changed, function (StoredText $refused, Faults $faults) use ($text): void {
            $problem = "The text of the email [{$text->name}] in [{$refused->locale}] isn't sent: {$faults->reason()}.";
            // The subject and the body each ask.
            if (! isset($this->reported[$problem])) {
                $this->reported[$problem] = true;
                report(new LogicException($problem));
            }
        });
    }

    /**
     * The words that go out in the current language: the team's in it or in the language without its region, then the
     * code's where the code has the language, then the team's in the fallback language, then the code's.
     *
     * @param  list<StoredText>  $changed  The team's texts of the email, the nearest scope's first.
     * @param  (Closure(StoredText, Faults): void)|null  $refused  Hears of each text that is passed over.
     */
    public function outgoing(EmailText $text, array $changed, ?Closure $refused = null): Wording
    {
        $locale = app()->getLocale();
        foreach (self::chain($locale) as $tag) {
            $wording = self::changedIn($text, $changed, $tag, $refused);
            if ($wording !== null) {
                return $wording;
            }
        }
        $default = $text->default();
        $fallback = app()->getFallbackLocale();
        if (StoredText::isLocale($locale, $fallback) || $this->withLocale($fallback, fn (): Wording => $text->default()) != $default) {
            return $default;
        }

        return self::changedIn($text, $changed, $fallback, $refused) ?? $default;
    }

    /**
     * @param  list<StoredText>  $changed
     * @param  (Closure(StoredText, Faults): void)|null  $refused
     */
    private static function changedIn(EmailText $email, array $changed, string $locale, ?Closure $refused): ?Wording
    {
        foreach ($changed as $text) {
            if (! $text->isIn($locale)) {
                continue;
            }
            $faults = Faults::of($email, $text->wording);
            if ($faults->isEmpty()) {
                return $text->wording;
            }
            if ($refused !== null) {
                $refused($text, $faults);
            }
        }

        return null;
    }

    /** @return list<string> */
    private function scopesOf(HasEmailText $email): array
    {
        $tenant = $email->emailTextTenant();
        $key = $tenant instanceof Model ? $tenant->getKey() : $tenant;

        return is_scalar($key) ? [(string) $key, StoredTexts::APPLICATION] : [StoredTexts::APPLICATION];
    }

    /** @return list<string> The language, and the one without its region, but for Chinese, whose regions write two scripts. */
    private static function chain(string $locale): array
    {
        $language = preg_split('/[-_]/', $locale)[0] ?? $locale;

        return $language === $locale || strcasecmp($language, 'zh') === 0 ? [$locale] : [$locale, $language];
    }

    /** Laravel's mail layout reads its content as Markdown, where a blank line ends the HTML. */
    private static function withoutBlankLines(string $html): string
    {
        return (string) preg_replace('/\R(?=\h*\R)/', '&#10;', trim($html));
    }
}
