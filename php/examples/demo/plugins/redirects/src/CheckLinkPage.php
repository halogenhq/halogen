<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Contracts\Session\Session;

/**
 * Tells the staff who answer a reader where the reader's link leads.
 *
 * @extends FormPage<LinksOverview>
 */
final class CheckLinkPage extends FormPage
{
    private const string CHECKED = 'redirects.checked';

    protected string $data = LinksOverview::class;

    public function __construct(private readonly Redirects $plugin, private readonly Session $session) {}

    public function slug(): string
    {
        return 'check-link';
    }

    public function title(): string
    {
        return __('Check a link');
    }

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Redirect::class;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Search;
    }

    public function navigationSort(): int
    {
        return 3;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function submitLabel(): string
    {
        return __('Check');
    }

    public function form(Columns $overview): Form
    {
        return Form::make([
            TextInput::make($overview->link)
                ->label(__('Link'))
                ->required()
                ->maxLength(2048)
                ->helperText(__('Paste the link that the reader sent, such as https://theforge.example/posts/a-headline.')),
            TextEntry::make($overview->answer)->label(__('Where it leads'))->placeholder(__('Check a link to see where it leads.')),
            TextEntry::make($overview->post_links)->label(__('Post links')),
            TextEntry::make($overview->kept)->label(__('Old links kept')),
        ]);
    }

    public function mount(): LinksOverview
    {
        $link = $this->session->get(self::CHECKED);
        $link = is_string($link) ? $link : '';

        return new LinksOverview($link, $link === '' ? '' : self::answer($link)[0], config()->string('redirects.post_path').'{slug}', Redirect::query()->count());
    }

    public function submit(Input $data): Notification
    {
        $this->session->put(self::CHECKED, $data->link);
        [$answer, $isRedirect] = self::answer($data->link);

        return Notification::make($answer)->status($isRedirect ? Status::Success : Status::Info);
    }

    /** @return array{string, bool} */
    private static function answer(string $link): array
    {
        $path = Redirect::pathOf($link);
        $redirect = Redirect::query()->where('from_path', $path)->first();

        return $redirect === null
            ? [__(':path has no redirect: the website serves it as it is.', ['path' => $path]), false]
            : [__(':path leads to :to, with a :code.', ['path' => $path, 'to' => $redirect->to_path, 'code' => (string) $redirect->status->code()]), true];
    }
}
