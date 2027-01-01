<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\MarkdownEditor;
use Halogen\Form\RichEditor;
use Halogen\Form\RichEditorNode;
use Halogen\Form\Slot;
use Halogen\Form\ToolbarButtonGroup;
use Halogen\RichContent\TextColor;
use Halogen\Schema\MarkdownEditorTool;
use Halogen\Schema\RichEditorTool as Tool;
use Halogen\Tests\Parity\Items\MeetupCard;

/** The forms of the corpus's rich and Markdown editors. */
final class Editors
{
    /** @return array<string, list<Form>> */
    public static function forms(): array
    {
        $post = new Columns(Post::class);

        return [
            'rich-editor' => [
                Form::make([RichEditor::make($post->content)->nullable()]),
                Form::make([RichEditor::make($post->excerpt)->nullable()->toolbarButtons([[Tool::Bold], [Tool::BulletList]])]),
            ],
            'rich-editor-collaborative' => [
                Form::make([RichEditor::make($post->content)->nullable()->toolbarButtons([[Tool::Bold, Tool::Italic], [Tool::Undo, Tool::Redo]])->collaborative()]),
            ],
            'rich-editor-content' => [
                Form::make([
                    RichEditor::make($post->content)->nullable()
                        ->toolbarButtons([[Tool::Bold, Tool::Italic], [Tool::CustomBlocks, Tool::MergeTags]])
                        ->customBlocks(MeetupCard::class)
                        ->mentions(User::class, fn (Columns $user) => $user->name)
                        ->mergeTags(['first_name' => 'First name']),
                ]),
            ],
            'rich-editor-tools' => [
                Form::make([
                    RichEditor::make($post->content)->nullable()
                        ->toolbarButtons([
                            [Tool::Bold, Tool::Highlight, Tool::TextColor],
                            [ToolbarButtonGroup::make('Heading', [Tool::H2, Tool::H3, Tool::H4])->textualButtons()],
                            [Tool::Table, Tool::Details, Tool::Grid],
                        ])
                        ->floatingToolbar(RichEditorNode::Table, Tool::TableAddRowAfter, Tool::TableDeleteRow)
                        ->textColors(TextColor::make('brand', '#b45309', '#fbbf24')->label('Brand'))
                        ->minHeight('16rem')->maxHeight('40rem')->withoutStickyToolbar()
                        ->minLength(10)->maxLength(300)->belowContent(Slot::characterCount()),
                ]),
            ],
            'markdown-editor' => [
                Form::make([MarkdownEditor::make($post->body)]),
                Form::make([MarkdownEditor::make($post->body)->toolbarButtons([[MarkdownEditorTool::Bold]])->default('Thanks!')]),
            ],
            'markdown-editor-attachments' => [
                Form::make([MarkdownEditor::make($post->body)->toolbarButtons([[MarkdownEditorTool::Bold, MarkdownEditorTool::Link], [MarkdownEditorTool::AttachFiles]])->minHeight('12rem')->maxHeight('24rem')]),
            ],
        ];
    }
}
