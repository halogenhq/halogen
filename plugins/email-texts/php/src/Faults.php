<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\RichContent\MergeTags;
use Halogen\RichContent\RichContentRenderer;

/**
 * Why a text isn't sent: the tags that it names and the email hasn't, and those that the email needs and it lacks.
 *
 * @internal
 */
final readonly class Faults
{
    /** @var list<string> */
    private array $unknown;

    /**
     * @param  list<string>  $unknownInSubject
     * @param  list<string>  $unknownInBody
     * @param  list<string>  $missing
     */
    private function __construct(private array $unknownInSubject, private array $unknownInBody, private array $missing)
    {
        $this->unknown = array_values(array_unique([...$unknownInSubject, ...$unknownInBody]));
    }

    public static function of(EmailText $email, Wording $wording): self
    {
        $subject = [];
        MergeTags::fill($wording->subject, function (string $tag) use (&$subject): string {
            $subject[] = $tag;

            return '';
        });
        $body = [];
        RichContentRenderer::make()->mergeTagsUsing(function (string $tag) use (&$body): string {
            $body[] = $tag;

            return '';
        })->toHtml($wording->body);

        return new self(
            array_values(array_unique(array_diff($subject, array_keys($email->subjectTags())))),
            array_values(array_unique(array_diff($body, array_keys($email->tags)))),
            array_values(array_diff($email->required, $subject, $body)),
        );
    }

    public function isEmpty(): bool
    {
        return $this->unknown === [] && $this->missing === [];
    }

    /** For the log. */
    public function reason(): string
    {
        return implode(', and ', array_filter([
            $this->unknown === [] ? null : 'the email has no '.self::listed($this->unknown),
            $this->missing === [] ? null : 'the email needs '.self::listed($this->missing),
        ]));
    }

    /** For the reader of the text. */
    public function notice(): ?string
    {
        return match (true) {
            $this->unknown !== [] => trans()->string('This text isn\'t sent, because the email has no :tags any more. The default goes out.', ['tags' => self::listed($this->unknown)]),
            $this->missing !== [] => trans()->string('This text isn\'t sent, because the email needs :tags. The default goes out.', ['tags' => self::listed($this->missing)]),
            default => null,
        };
    }

    /**
     * For whoever saves the text.
     *
     * @return array<string, list<string>> The messages of each input that has some.
     */
    public function refusals(): array
    {
        $refusals = [];
        if ($this->unknownInSubject !== []) {
            $refusals['subject'][] = trans()->string('The email has no :tags.', ['tags' => self::listed($this->unknownInSubject)]);
        }
        if ($this->unknownInBody !== []) {
            $refusals['body'][] = trans()->string('The email has no :tags.', ['tags' => self::listed($this->unknownInBody)]);
        }
        if ($this->missing !== []) {
            $refusals['body'][] = trans()->string('Keep :tags in the text, since the email needs it.', ['tags' => self::listed($this->missing)]);
        }

        return $refusals;
    }

    /** @param list<string> $tags */
    private static function listed(array $tags): string
    {
        return implode(', ', array_map(fn (string $tag): string => "{{ {$tag} }}", $tags));
    }
}
