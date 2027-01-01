<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Closure;
use Halogen\RichContent\MergeTags;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Markdown;
use Illuminate\Support\HtmlString;
use Illuminate\View\Factory;
use LogicException;

/**
 * What the code says of an email that the team words:
 *
 *     return $text->name('order-shipped')->label('Order shipped')
 *         ->tags(['customer_name' => 'Customer name', 'track_button' => 'Track button'])
 *         ->htmlTags('track_button')
 *         ->requiredTags('track_button')
 *         ->defaultUsing(fn (): DefaultText => new DefaultText('Your order is on its way', '<p>{{ track_button }}</p>'));
 */
final class EmailText
{
    /** @internal */
    public private(set) string $name = '';

    /** @internal */
    public private(set) string $label = '';

    /** @internal */
    public private(set) ?string $description = null;

    /**
     * @internal
     *
     * @var array<string, string>
     */
    public private(set) array $tags = [];

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $required = [];

    /** @var list<string> */
    private array $html = [];

    /**
     * @internal
     *
     * @var view-string|null
     */
    public private(set) ?string $view = null;

    /** @var (Closure(): DefaultText)|null */
    private ?Closure $default = null;

    /** What the table and the URL call the email, in kebab case. A text of another name is another email's. */
    public function name(string $name): self
    {
        $this->name = $name;

        return $this;
    }

    /** What the team calls the email. */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** When the email goes out, in a line under the heading of its page. */
    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** @param array<string, string> $tags The label of each tag that a text may use, by its name. */
    public function tags(array $tags): self
    {
        $this->tags = $tags;

        return $this;
    }

    /** The tags that a text keeps, such as the link that the email is for. */
    public function requiredTags(string ...$names): self
    {
        $this->required = array_values($names);

        return $this;
    }

    /** The tags whose value is HTML, such as a button. Only the body takes them. */
    public function htmlTags(string ...$names): self
    {
        $this->html = array_values($names);

        return $this;
    }

    /**
     * The view around the body, in place of Laravel's mail layout. It shows `$body`, and may read `$subject`.
     *
     * @param  view-string  $name
     */
    public function view(string $name): self
    {
        $this->view = $name;

        return $this;
    }

    /** @param Closure(): DefaultText $text Runs in the language of the email. */
    public function defaultUsing(Closure $text): self
    {
        $this->default = $text;

        return $this;
    }

    /** A button of Laravel's mail components, as the value of a tag that `htmlTags()` names. */
    public static function button(string $label, string $url): HtmlString
    {
        $views = app(Factory::class);
        // The text of another email may have left its own components there.
        $views->flushFinderCache();
        $views->replaceNamespace('mail', app(Markdown::class)->htmlComponentPaths());

        return new HtmlString(trim($views->make('halogen-email-texts::button', ['label' => $label, 'url' => $url])->render()));
    }

    /**
     * @internal
     *
     * @param  class-string<HasEmailText>  $email
     */
    public static function of(string $email): self
    {
        $text = $email::emailText(new self);
        $problem = $text->problem($email);
        if ($problem !== null) {
            throw new LogicException("{$email}::emailText() {$problem}");
        }

        return $text;
    }

    /** @internal */
    public function isHtml(string $tag): bool
    {
        return in_array($tag, $this->html, true);
    }

    /**
     * @internal
     *
     * @return array<string, string>
     */
    public function subjectTags(): array
    {
        return array_diff_key($this->tags, array_flip($this->html));
    }

    /** @internal The code's text in the current language, as the rich editor stores one: a tag of the body is an element. */
    public function default(): Wording
    {
        $text = ($this->default ?? throw new LogicException('The email has no default text.'))();

        return new Wording($text->subject, MergeTags::fill($text->body, fn (string $tag): string => '<span data-type="mergeTag" data-id="'.e($tag).'">{{ '.e($tag).' }}</span>'));
    }

    /** @param class-string<HasEmailText> $email */
    private function problem(string $email): ?string
    {
        $unknown = array_diff([...$this->required, ...$this->html], array_keys($this->tags));

        return match (true) {
            ! is_subclass_of($email, Mailable::class) => 'is of a class that isn\'t a mailable: extend Illuminate\Mail\Mailable.',
            preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $this->name) !== 1 => 'needs a name() in kebab case, such as order-shipped.',
            $this->label === '' => 'has no label().',
            $this->default === null => 'has no defaultUsing(), which gives the text that goes out until the team changes it.',
            $unknown !== [] => 'names ['.implode('], [', $unknown).'] in requiredTags() or htmlTags(), and has no such tag: add it to tags().',
            default => null,
        };
    }
}
