package form

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

// As Filament's, without its table.
var defaultRichToolbar = [][]schema.RichEditorTool{
	{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolUnderline, schema.RichEditorToolStrike, schema.RichEditorToolSubscript, schema.RichEditorToolSuperscript, schema.RichEditorToolLink},
	{schema.RichEditorToolH2, schema.RichEditorToolH3},
	{schema.RichEditorToolAlignStart, schema.RichEditorToolAlignCenter, schema.RichEditorToolAlignEnd},
	{schema.RichEditorToolBlockquote, schema.RichEditorToolCodeBlock, schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
	{schema.RichEditorToolAttachFiles},
	{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
}

// As Filament's.
var attachedImageTypes = []string{"image/png", "image/jpeg", "image/gif", "image/webp"}

// In kilobytes.
const attachedImageMaxSize = 12_288

func attachments(storage files.Storage) files.Upload {
	return files.Upload{Storage: storage, Rules: files.Rules{Image: true, AcceptedFileTypes: attachedImageTypes, MaxSize: attachedImageMaxSize}}
}

// RichEditorNode is a node that a floating toolbar shows beside, by TipTap's
// name of the node the cursor is in.
type RichEditorNode string

// The values of RichEditorNode.
const (
	RichEditorNodeParagraph   RichEditorNode = "paragraph"
	RichEditorNodeHeading     RichEditorNode = "heading"
	RichEditorNodeLead        RichEditorNode = "lead"
	RichEditorNodeBlockquote  RichEditorNode = "blockquote"
	RichEditorNodeCodeBlock   RichEditorNode = "codeBlock"
	RichEditorNodeBulletList  RichEditorNode = "bulletList"
	RichEditorNodeOrderedList RichEditorNode = "orderedList"
	RichEditorNodeImage       RichEditorNode = "image"
	RichEditorNodeDetails     RichEditorNode = "details"
	RichEditorNodeTable       RichEditorNode = "table"
	RichEditorNodeGrid        RichEditorNode = "grid"
)

// ToolbarItem is a button of a rich editor's toolbar, a
// [schema.RichEditorTool], or a dropdown of buttons, a [ToolbarButtonGroup].
type ToolbarItem interface {
	toolbarItem() schema.RichEditorToolbarItem
}

// ToolbarButtonGroup is a dropdown of a rich editor's toolbar, as
// Filament's: its trigger shows the icon of its tool that is on where the
// cursor is, or else its first tool's, unless Icon fixes one.
type ToolbarButtonGroup struct {
	group    schema.ToolbarButtonGroup
	labelKey *i18n.Label
}

// NewToolbarButtonGroup returns a dropdown named label, which holds tools:
//
//	form.NewToolbarButtonGroup("Heading", schema.RichEditorToolH2, schema.RichEditorToolH3).TextualButtons()
func NewToolbarButtonGroup[T i18n.Words](label T, tools ...schema.RichEditorTool) *ToolbarButtonGroup {
	words, key := messages.WordsOf(label)

	return &ToolbarButtonGroup{group: schema.ToolbarButtonGroup{Label: words, Tools: tools}, labelKey: key}
}

// Icon fixes the trigger's icon, whatever tool is on.
func (g *ToolbarButtonGroup) Icon(icon schema.Icon) *ToolbarButtonGroup {
	g.group.Icon = icon

	return g
}

// TextualButtons lists the dropdown's tools by their labels beside their
// icons.
func (g *ToolbarButtonGroup) TextualButtons() *ToolbarButtonGroup {
	g.group.TextualButtons = new(true)

	return g
}

func (g *ToolbarButtonGroup) toolbarItem() schema.RichEditorToolbarItem {
	return schema.RichEditorToolbarItem{Group: new(g.group)}
}

// Tool is a button of a rich editor's toolbar among its dropdowns.
type Tool schema.RichEditorTool

func (t Tool) toolbarItem() schema.RichEditorToolbarItem {
	return schema.RichEditorToolbarItem{Tool: schema.RichEditorTool(t)}
}

// RichEditor is a rich text editor, built on TipTap, for a text column,
// which it writes HTML into, or a db.JSON[map[string]any] column, which it
// writes TipTap's JSON document into.
//
// The server sanitizes the content of every save against an allow-list of
// the elements, attributes and URL schemes that the editor writes, so the
// stored content is safe whatever the browser sends: a script, an onerror
// attribute or a javascript: link is dropped, and so are the custom blocks,
// mentions and merge tags that the editor doesn't declare. An empty editor
// writes null, or an empty text to a column that doesn't take null.
//
// Images attach as a [FileUpload]'s files upload, and take its tamper
// protection: each image's data-id must be a token that this session
// uploaded for the field, or the path of an image that the record being
// edited holds, or the save is a 422. The save stores each upload on the
// attachments' disk, the default disk unless FileAttachmentsDisk names
// another, and once it commits, deletes the images that the content no
// longer holds. An image on a public disk keeps its URL in the content; a
// private one shows through a signed URL that the edit page makes.
type RichEditor struct {
	field[*RichEditor]

	toolbar [][]schema.RichEditorToolbarItem
	// The labels of the toolbar's dropdowns, by their words.
	toolbarKeys     messages.Labels
	floating        map[string][]schema.RichEditorTool
	textColors      []*richcontent.TextColor
	ownColors       bool
	withoutSticky   bool
	minHeight       string
	maxHeight       string
	minLength       *int
	maxLength       *int
	resizableImages bool
	collaborative   bool
	linkProtocols   []string
	blocks          []richcontent.Block
	extensions      []richcontent.Extension
	mentions        *bind.Mentions
	mergeTags       []schema.MergeTag
	mergeTagKeys    messages.Labels
	upload          files.Upload
	problems        []error
}

// NewRichEditor returns an editor of the column of field, a pointer to a
// field of the probe that the resource's form function receives: a text
// column for HTML, or a db.JSON[map[string]any] for TipTap's JSON document.
// Its attachments are images of up to 12 MB:
//
//	form.NewRichEditor(&p.Content).ColumnSpanFull()
func NewRichEditor[V any](field *V) *RichEditor {
	e := &RichEditor{upload: attachments(files.Storage{})}
	e.field = newField(e, field)
	for _, group := range defaultRichToolbar {
		var items []schema.RichEditorToolbarItem
		for _, tool := range group {
			items = append(items, schema.RichEditorToolbarItem{Tool: tool})
		}
		e.toolbar = append(e.toolbar, items)
	}

	return e
}

// ToolbarButtons sets the toolbar's buttons, in groups:
//
//	form.NewRichEditor(&p.Content).ToolbarButtons(
//		[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic},
//		[]schema.RichEditorTool{schema.RichEditorToolLink},
//	)
func (e *RichEditor) ToolbarButtons(groups ...[]schema.RichEditorTool) *RichEditor {
	e.toolbar, e.toolbarKeys = nil, nil
	for _, group := range groups {
		items := make([]schema.RichEditorToolbarItem, len(group))
		for i, tool := range group {
			items[i] = schema.RichEditorToolbarItem{Tool: tool}
		}
		e.toolbar = append(e.toolbar, items)
	}

	return e
}

// ToolbarItems sets the toolbar's buttons and dropdowns, in groups, a
// button as a [Tool] and a dropdown as a [ToolbarButtonGroup]:
//
//	form.NewRichEditor(&p.Content).ToolbarItems(
//		[]form.ToolbarItem{form.Tool(schema.RichEditorToolBold), form.NewToolbarButtonGroup("Heading", schema.RichEditorToolH2, schema.RichEditorToolH3)},
//	)
func (e *RichEditor) ToolbarItems(groups ...[]ToolbarItem) *RichEditor {
	e.toolbar, e.toolbarKeys = nil, nil
	for _, group := range groups {
		items := make([]schema.RichEditorToolbarItem, len(group))
		for i, item := range group {
			items[i] = item.toolbarItem()
			if dropdown, ok := item.(*ToolbarButtonGroup); ok && dropdown.labelKey != nil {
				e.toolbarKeys.Add(dropdown.group.Label, *dropdown.labelKey)
			}
		}
		e.toolbar = append(e.toolbar, items)
	}

	return e
}

// The toolbar's dropdowns, the merge tags and the custom blocks named in the
// request's language.
func (e *RichEditor) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	namedBlocks := len(e.blocks) > 0
	if len(e.toolbarKeys) == 0 && len(e.mergeTagKeys) == 0 && !namedBlocks {
		return nil
	}
	toolbar, keys, tags, tagKeys, blocks := e.toolbar, e.toolbarKeys, e.mergeTags, e.mergeTagKeys, slices.Clone(e.blocks)

	return func(ctx context.Context) (map[string]any, error) {
		props := map[string]any{}
		if namedBlocks {
			named := make([]schema.RichEditorBlock, len(blocks))
			for i, block := range blocks {
				named[i] = schema.RichEditorBlock{ID: block.BlockID(), Label: block.BlockLabel().Message(ctx), Icon: block.BlockIcon()}
			}
			props["customBlocks"] = named
		}
		if len(tagKeys) > 0 {
			props["mergeTags"] = wordedMergeTags(ctx, tags, tagKeys)
		}
		if len(keys) == 0 {
			return props, nil
		}
		words := keys.In(ctx)
		worded := make([][]schema.RichEditorToolbarItem, len(toolbar))
		for i, group := range toolbar {
			worded[i] = slices.Clone(group)
			for j, item := range worded[i] {
				if item.Group == nil {
					continue
				}
				if label, ok := words[item.Group.Label]; ok {
					dropdown := *item.Group
					dropdown.Label = label
					worded[i][j].Group = &dropdown
				}
			}
		}
		props["toolbarButtons"] = worded

		return props, nil
	}
}

// WithoutToolbarButtons takes tools off the toolbar and out of its
// dropdowns.
func (e *RichEditor) WithoutToolbarButtons(tools ...schema.RichEditorTool) *RichEditor {
	var toolbar [][]schema.RichEditorToolbarItem
	for _, group := range e.toolbar {
		var kept []schema.RichEditorToolbarItem
		for _, item := range group {
			if item.Group != nil {
				dropdown := *item.Group
				dropdown.Tools = slices.DeleteFunc(slices.Clone(dropdown.Tools), func(tool schema.RichEditorTool) bool { return slices.Contains(tools, tool) })
				if len(dropdown.Tools) > 0 {
					kept = append(kept, schema.RichEditorToolbarItem{Group: &dropdown})
				}
				continue
			}
			if !slices.Contains(tools, item.Tool) {
				kept = append(kept, item)
			}
		}
		if len(kept) > 0 {
			toolbar = append(toolbar, kept)
		}
	}
	e.toolbar = toolbar

	return e
}

// FloatingToolbar shows tools beside the cursor while it is in a node of
// kind node. Where nodes nest, as a table in a grid, the cursor's innermost
// node's toolbar shows.
func (e *RichEditor) FloatingToolbar(node RichEditorNode, tools ...schema.RichEditorTool) *RichEditor {
	if e.floating == nil {
		e.floating = map[string][]schema.RichEditorTool{}
	}
	e.floating[string(node)] = tools

	return e
}

// TextColors sets the colors that the text color tool offers, in order, in
// place of the defaults. The content keeps only these colors' names.
func (e *RichEditor) TextColors(colors ...*richcontent.TextColor) *RichEditor {
	e.textColors, e.ownColors = colors, true

	return e
}

// WithoutStickyToolbar lets the toolbar scroll away with the content,
// rather than stay at the top of the view while the editor is in it.
func (e *RichEditor) WithoutStickyToolbar() *RichEditor {
	e.withoutSticky = true

	return e
}

// MinHeight sets the editor's least height, a CSS length such as "16rem",
// which is 10rem unless set.
func (e *RichEditor) MinHeight(height string) *RichEditor {
	e.minHeight = height
	e.problems = append(e.problems, checkLength(height))

	return e
}

// MaxHeight sets the editor's greatest height, a CSS length such as
// "40rem", past which its content scrolls.
func (e *RichEditor) MaxHeight(height string) *RichEditor {
	e.maxHeight = height
	e.problems = append(e.problems, checkLength(height))

	return e
}

// MaxLength allows at most length characters of text. The markup, the images
// and the line ends don't count. The editor takes a longer text and the save
// refuses it, so show the count with BelowContent(form.NewCharacterCountSlot()).
func (e *RichEditor) MaxLength(length int) *RichEditor {
	e.maxLength = new(length)

	return e
}

// MinLength requires at least length characters of text, when the editor
// isn't empty.
func (e *RichEditor) MinLength(length int) *RichEditor {
	e.minLength = new(length)

	return e
}

// ResizableImages lets the user resize an image by its handles, which
// stores its width and height.
func (e *RichEditor) ResizableImages() *RichEditor {
	e.resizableImages = true

	return e
}

// Collaborative makes the editor one shared document per record, which the
// users who may edit the record write together, each seeing the others'
// carets, as the panel's CollaborationDrafts keeps it. The document syncs as
// a draft that reaches the record only through a save, and an image that
// one of them attaches is any of them's to save. The panel fails to boot
// without Broadcasting, which carries the edits between the browsers.
func (e *RichEditor) Collaborative() *RichEditor {
	e.collaborative = true

	return e
}

// LinkProtocols lets links take the URL schemes protocols beside http,
// https, mailto and tel, as in LinkProtocols("ftp"). A scheme that runs
// script or embeds content, such as javascript or data, fails the boot.
func (e *RichEditor) LinkProtocols(protocols ...string) *RichEditor {
	e.linkProtocols = protocols
	for _, protocol := range protocols {
		e.problems = append(e.problems, richtext.CheckLinkProtocol(protocol))
	}

	return e
}

// CustomBlock lets the user insert block, such as a [CustomBlock], from the
// custom blocks tool, which the toolbar needs:
// schema.RichEditorToolCustomBlocks. The content keeps a block of a type
// that the editor declares, with a config that decodes into it, and drops
// any other.
func (e *RichEditor) CustomBlock(block richcontent.Block) *RichEditor {
	e.blocks = append(e.blocks, block)

	return e
}

// Extension adds the TipTap extensions of extension, which the renderer's
// registry holds under its Name, and whose elements, nodes and marks the
// content keeps:
//
//	form.NewRichEditor(&p.Content).Extension(callouts.Extension)
func (e *RichEditor) Extension(extension richcontent.Extension) *RichEditor {
	if extension.Name == "" {
		e.problems = append(e.problems, errors.New("its extension has no name: give it the name its TipTap extensions are registered under"))
	}
	if !slices.ContainsFunc(e.extensions, func(added richcontent.Extension) bool { return added.Name == extension.Name }) {
		e.extensions = append(e.extensions, extension)
	}

	return e
}

// Mentions lets the user mention a record of R by typing @, from the first
// 50 records of R's resource in the panel whose column that title returns,
// which labels each, holds what the user types, or one of those that
// searchable returns instead when it isn't nil. The content stores a mention
// as the record's key and its label at the time:
//
//	form.NewRichEditor(&p.Content).Mentions(
//		func(u *models.User) *string { return &u.Name },
//		func(u *models.User) []any { return []any{&u.Name, &u.Email} },
//	)
func (e *RichEditor) Mentions[R, V any](title func(record *R) *V, searchable func(record *R) []any) *RichEditor {
	column, titleErr := bind.ColumnBy(title)
	var searched []string
	var searchErr error
	if searchable != nil {
		searched, searchErr = bind.ColumnsBy(searchable)
	}
	records, err := bind.NewRecords(bind.Choices{Model: rows.ModelOf[R](), Title: column, Search: searched})
	if err := cmp.Or(titleErr, searchErr, err); err != nil {
		e.problems = append(e.problems, fmt.Errorf("its mentions: %w", err))
	}
	e.mentions = &bind.Mentions{Model: reflect.TypeFor[R](), Records: records}

	return e
}

// MergeTags lets the user insert tags by typing {{ or from the merge tags
// tool, schema.RichEditorToolMergeTags, each a form.Option of its name and its
// label. The content stores a tag by its name and keeps only these; a
// renderer replaces each with its value.
func (e *RichEditor) MergeTags(tags ...SelectOption) *RichEditor {
	e.mergeTags, e.mergeTagKeys = mergeTagsOf(tags)

	return e
}

func mergeTagsOf(options []SelectOption) ([]schema.MergeTag, messages.Labels) {
	var tags []schema.MergeTag
	var keys messages.Labels
	for _, option := range options {
		tags = append(tags, schema.MergeTag{Name: option.Value, Label: keys.Add(option.Value, option.Label)})
	}

	return tags, keys
}

func unnamedMergeTag(column string, tags []schema.MergeTag) error {
	if !slices.ContainsFunc(tags, func(tag schema.MergeTag) bool { return tag.Name == "" }) {
		return nil
	}

	return fmt.Errorf("the %s field has a merge tag without a name", column)
}

func wordedMergeTags(ctx context.Context, tags []schema.MergeTag, keys messages.Labels) []schema.MergeTag {
	labels, worded := keys.In(ctx), slices.Clone(tags)
	for i, tag := range worded {
		if label, ok := labels[tag.Name]; ok {
			worded[i].Label = label
		}
	}

	return worded
}

// FileAttachmentsAcceptedFileTypes takes only images of these MIME types,
// which the upload checks by the file's content.
func (e *RichEditor) FileAttachmentsAcceptedFileTypes(types ...string) *RichEditor {
	e.upload.Rules.AcceptedFileTypes = types

	return e
}

// FileAttachmentsMaxSize takes images of at most kilobytes kilobytes of
// 1,024 bytes.
func (e *RichEditor) FileAttachmentsMaxSize(kilobytes int) *RichEditor {
	e.upload.Rules.MaxSize = int64(kilobytes)

	return e
}

// FileAttachmentsDisk stores the attached images on the disk named disk.
// The images of the disk named public have public URLs, which the content
// keeps, and any other disk's show through signed URLs that expire, unless
// FileAttachmentsVisibility says otherwise.
func (e *RichEditor) FileAttachmentsDisk(disk string) *RichEditor {
	e.upload.Storage.Disk = disk

	return e
}

// FileAttachmentsDirectory stores the attached images in directory of the
// disk, such as "attachments".
func (e *RichEditor) FileAttachmentsDirectory(directory string) *RichEditor {
	e.upload.Directory = strings.Trim(directory, "/")

	return e
}

// FileAttachmentsVisibility sets whether the content keeps the images'
// public URLs, or the editor shows them through signed URLs that last 30
// minutes.
func (e *RichEditor) FileAttachmentsVisibility(visibility schema.FileVisibility) *RichEditor {
	e.upload.Storage.Visibility = visibility

	return e
}

// WithoutDeletingFilesWithRecord keeps the attached images on their disk
// when their record is deleted for good, such as those of content that the
// application publishes elsewhere. Without it they go with the record, as
// [FileUpload.WithoutDeletingFilesWithRecord] tells.
func (e *RichEditor) WithoutDeletingFilesWithRecord() *RichEditor {
	e.upload.KeptWithoutRecord = true

	return e
}

func (e *RichEditor) hasTool(tool schema.RichEditorTool) bool {
	for _, group := range e.toolbar {
		for _, item := range group {
			if item.Tool == tool || item.Group != nil && slices.Contains(item.Group.Tools, tool) {
				return true
			}
		}
	}
	for _, tools := range e.floating {
		if slices.Contains(tools, tool) {
			return true
		}
	}

	return false
}

func (e *RichEditor) colors() []*richcontent.TextColor {
	switch {
	case !e.hasTool(schema.RichEditorToolTextColor):
		return nil
	case e.ownColors:
		return e.textColors
	}

	return richcontent.DefaultTextColors()
}

func (e *RichEditor) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	resolved, err := e.resolve(probe)
	if err != nil {
		return schema.Component{}, nil, err
	}
	problems := slices.Clone(e.problems)
	column := resolved.field
	editor := &schema.RichEditor{
		FieldBase:                        resolved.base,
		FileAttachmentsAcceptedFileTypes: e.upload.Rules.AcceptedFileTypes,
		ToolbarButtons:                   e.toolbar,
		FloatingToolbars:                 maps.Clone(e.floating),
		LinkProtocols:                    e.linkProtocols,
		Mentions:                         optional.Of(e.mentions != nil),
		MergeTags:                        e.mergeTags,
		MinHeight:                        optional.Of(e.minHeight),
		MaxHeight:                        optional.Of(e.maxHeight),
		ResizableImages:                  optional.Of(e.resizableImages),
		Collaborative:                    optional.Of(e.collaborative),
		WithoutStickyToolbar:             optional.Of(e.withoutSticky),
		Nullable:                         optional.Of(isNullable(column.Type)),
	}
	if e.upload.Rules.MaxSize > 0 {
		editor.FileAttachmentsMaxSize = new(int(e.upload.Rules.MaxSize))
	}
	rules := &richtext.Rules{Schemes: e.linkProtocols, Mentions: e.mentions != nil}
	for _, block := range e.blocks {
		rules.Blocks = append(rules.Blocks, block)
	}
	for _, extension := range e.extensions {
		rules.Extensions = append(rules.Extensions, richtext.Extension(extension))
	}
	for _, extension := range e.extensions {
		editor.Extensions = append(editor.Extensions, extension.Name)
	}
	for _, color := range e.colors() {
		offered, problem := color.BindTextColor()
		problems = append(problems, problem)
		editor.TextColors = append(editor.TextColors, offered)
		rules.Colors = append(rules.Colors, offered.Name)
	}
	for _, tag := range e.mergeTags {
		rules.MergeTags = append(rules.MergeTags, tag.Name)
	}
	for _, block := range e.blocks {
		if slices.ContainsFunc(editor.CustomBlocks, func(b schema.RichEditorBlock) bool { return b.ID == block.BlockID() }) {
			problems = append(problems, fmt.Errorf("the %s editor declares the custom block %s twice: keep one", column.Column, block.BlockID()))
		}
		label := block.BlockLabel().Message(context.Background())
		editor.CustomBlocks = append(editor.CustomBlocks, schema.RichEditorBlock{ID: block.BlockID(), Label: label, Icon: block.BlockIcon()})
	}
	input := resolved.input
	if e.minLength != nil || e.maxLength != nil {
		editor.MinLength, editor.MaxLength = wireLength(e.minLength), wireLength(e.maxLength)
		input.Rules = append([]validation.Rule{textLength{min: e.minLength, max: e.maxLength, rules: rules}}, input.Rules...)
		input.Describes = describedLength(e.minLength, e.maxLength)
	}
	input.Upload = new(e.upload)
	input.Content = &bind.Content{Format: richtext.FormatHTML, Rules: rules, Mentions: e.mentions, Collaborative: e.collaborative}
	switch inner, isJSON := bind.JSONValue(valueType(column.Type)); {
	case valueType(column.Type).Kind() == reflect.String:
		input.Wire, input.Dehydrate = column.Type, sanitizedHTML(rules, isNullable(column.Type))
		input.Canonical = func(stored jsontext.Value) (jsontext.Value, error) {
			return cleaned(stored, func(html string) (string, bool) {
				html = richtext.SanitizeHTML(html, rules)
				return html, richtext.IsBlankHTML(html)
			})
		}
	case isJSON && inner == reflect.TypeFor[map[string]any]():
		editor.JSON = new(true)
		input.Content.Format = richtext.FormatDocument
		wire, dehydrate := unwrapped(column.Type)
		input.Wire, input.Dehydrate = wire, sanitizedDocument(rules, dehydrate)
		input.Canonical = func(stored jsontext.Value) (jsontext.Value, error) {
			return cleaned(stored, func(document map[string]any) (map[string]any, bool) {
				document = richtext.SanitizeDocument(document, rules)
				return document, richtext.IsBlankDocument(document)
			})
		}
	default:
		problems = append(problems, fmt.Errorf("the %s editor writes HTML or a JSON document, which its column, of type %s, can't hold: use a string or a db.JSON[map[string]any]", column.Column, column.Type))
	}
	problems = append(problems, unnamedMergeTag(column.Column, e.mergeTags))
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{RichEditor: editor})

	return component, []bind.Input{input}, err
}

// textLength limits the characters of a content's text, as a save keeps it. An editor that holds no text is blank,
// which only Required refuses.
type textLength struct {
	min, max *int
	rules    *richtext.Rules
}

func (l textLength) Validate(ctx context.Context, field validation.Field) error {
	length, ok := l.of(reflect.ValueOf(field.Value))
	switch {
	case !ok:
		return nil
	case l.min != nil && length < *l.min:
		return &validation.Failure{Rule: string(RuleKindMinLength), Message: messages.Message(ctx, "validation.min.string"), Replace: map[string]string{"min": strconv.Itoa(*l.min)}}
	case l.max != nil && length > *l.max:
		return &validation.Failure{Rule: string(RuleKindMaxLength), Message: messages.Message(ctx, "validation.max.string"), Replace: map[string]string{"max": strconv.Itoa(*l.max)}}
	}

	return nil
}

func (l textLength) of(value reflect.Value) (length int, ok bool) {
	for value.Kind() == reflect.Pointer {
		value = value.Elem()
	}
	switch value.Kind() {
	case reflect.String:
		content := richtext.SanitizeHTML(value.String(), l.rules)
		return richtext.HTMLLength(content), !richtext.IsBlankHTML(content)
	case reflect.Map:
		document, _ := value.Interface().(map[string]any)
		document = richtext.SanitizeDocument(document, l.rules)
		return richtext.DocumentLength(document), !richtext.IsBlankDocument(document)
	}

	return 0, false
}

func wireLength(length *int) *int64 {
	if length == nil {
		return nil
	}

	return new(int64(*length))
}

func describedLength(least, most *int) string {
	limits := ""
	switch {
	case least == nil:
		limits = fmt.Sprintf("At most %d", *most)
	case most == nil:
		limits = fmt.Sprintf("At least %d", *least)
	default:
		limits = fmt.Sprintf("Between %d and %d", *least, *most)
	}

	return limits + " characters of text, without the markup."
}

// cleaned is a stored content as a save that didn't change it would write it, which leaves the stored one as it is.
func cleaned[T any](stored jsontext.Value, clean func(T) (T, bool)) (jsontext.Value, error) {
	var content *T
	if len(stored) == 0 {
		return nil, nil
	}
	if err := json.Unmarshal(stored, &content); err != nil || content == nil {
		return stored, err
	}
	kept, isBlank := clean(*content)
	if isBlank {
		return jsontext.Value("null"), nil
	}

	return json.Marshal(kept, json.Deterministic(true))
}

// An empty editor is null, or an empty text for a column that doesn't take null.
func sanitizedHTML(rules *richtext.Rules, nullable bool) func(wire, column reflect.Value) error {
	return func(wire, column reflect.Value) error {
		text := wire
		if nullable {
			if wire.IsNil() {
				column.SetZero()
				return nil
			}
			text = wire.Elem()
		}
		content := richtext.SanitizeHTML(text.String(), rules)
		switch {
		case richtext.IsBlankHTML(content) && nullable:
			column.SetZero()
		case richtext.IsBlankHTML(content):
			column.SetString("")
		case nullable:
			column.Set(reflect.ValueOf(&content).Convert(column.Type()))
		default:
			column.SetString(content)
		}
		return nil
	}
}

// An empty editor is null, or an empty document for a column that doesn't take null.
func sanitizedDocument(rules *richtext.Rules, dehydrate func(wire, column reflect.Value) error) func(wire, column reflect.Value) error {
	return func(wire, column reflect.Value) error {
		document := wire
		if wire.Kind() == reflect.Pointer {
			if wire.IsNil() {
				return dehydrate(wire, column)
			}
			document = wire.Elem()
		}
		clean := richtext.SanitizeDocument(document.Interface().(map[string]any), rules)
		if richtext.IsBlankDocument(clean) && wire.Kind() == reflect.Pointer {
			return dehydrate(reflect.Zero(wire.Type()), column)
		}
		value := reflect.ValueOf(clean)
		if wire.Kind() == reflect.Pointer {
			value = reflect.ValueOf(&clean)
		}
		return dehydrate(value, column)
	}
}

func checkLength(length string) error {
	if strings.TrimSpace(length) == "" || strings.ContainsAny(length, ";{}<>") {
		return fmt.Errorf("%q isn't a CSS length: give one such as 18rem or 280px", length)
	}

	return nil
}
