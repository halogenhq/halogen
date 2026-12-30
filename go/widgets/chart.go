package widgets

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Chart is a chart of datasets over labels, which loads once it scrolls
// into view.
type Chart struct {
	chart        schema.Chart
	filterLabels []i18n.Label
	// datasetLabels are the label of each of chart.Datasets.
	datasetLabels []i18n.Label
	// datasetLinks are the lists behind the values of each of chart.Datasets.
	datasetLinks [][]listLink
	emptyState   *EmptyState
	problems     []error
}

// NewChart returns an empty chart of type chartType.
func NewChart(chartType schema.ChartType) *Chart {
	return &Chart{chart: schema.Chart{Type: chartType}}
}

// NewLineChart returns an empty line chart.
func NewLineChart() *Chart { return NewChart(schema.ChartTypeLine) }

// NewBarChart returns an empty bar chart.
func NewBarChart() *Chart { return NewChart(schema.ChartTypeBar) }

// NewAreaChart returns an empty area chart.
func NewAreaChart() *Chart { return NewChart(schema.ChartTypeArea) }

// NewPieChart returns an empty pie chart.
func NewPieChart() *Chart { return NewChart(schema.ChartTypePie) }

// NewDoughnutChart returns an empty doughnut chart.
func NewDoughnutChart() *Chart { return NewChart(schema.ChartTypeDoughnut) }

// NewRadarChart returns an empty radar chart.
func NewRadarChart() *Chart { return NewChart(schema.ChartTypeRadar) }

// NewPolarAreaChart returns an empty polar area chart.
func NewPolarAreaChart() *Chart { return NewChart(schema.ChartTypePolarArea) }

// NewScatterChart returns an empty scatter chart, of datasets of points.
func NewScatterChart() *Chart { return NewChart(schema.ChartTypeScatter) }

// NewBubbleChart returns an empty bubble chart, of datasets of bubbles.
func NewBubbleChart() *Chart { return NewChart(schema.ChartTypeBubble) }

// Labels sets the labels of the chart's values, in order.
func (c *Chart) Labels(labels ...string) *Chart {
	c.chart.Labels = labels

	return c
}

// Dataset adds dataset to the chart.
func (c *Chart) Dataset(dataset *Dataset) *Chart {
	c.chart.Datasets = append(c.chart.Datasets, dataset.dataset)
	c.datasetLabels = append(c.datasetLabels, dataset.label)
	c.datasetLinks = append(c.datasetLinks, dataset.links)

	return c
}

// Trend adds trend's values as the dataset labelled label, over its buckets'
// labels, with its interval and whether its last bucket is still in progress.
func (c *Chart) Trend[T i18n.Words](label T, trend []TrendValue) *Chart {
	labels := make([]string, len(trend))
	data := make([]float64, len(trend))
	links := make([]listLink, len(trend))
	for i, value := range trend {
		labels[i], data[i], links[i] = value.Label(), value.Aggregate, value.link
	}
	if len(trend) > 0 {
		c.chart.Interval = trend[0].Interval
		c.chart.Partial = optional.Of(trend[len(trend)-1].Partial)
	}

	return c.Labels(labels...).Dataset(NewDataset(label, data...).linked(links))
}

// Partition adds partition's values as the dataset labelled label, over its
// groups' labels.
func (c *Chart) Partition[T i18n.Words](label T, partition []PartitionValue) *Chart {
	labels := make([]string, len(partition))
	data := make([]float64, len(partition))
	links := make([]listLink, len(partition))
	for i, value := range partition {
		labels[i], data[i], links[i] = value.Label, value.Aggregate, value.link
	}

	return c.Labels(labels...).Dataset(NewDataset(label, data...).linked(links))
}

// Stacked stacks a bar or area chart's datasets.
func (c *Chart) Stacked() *Chart {
	c.chart.Stacked = new(true)

	return c
}

// Horizontal draws a bar chart's bars across.
func (c *Chart) Horizontal() *Chart {
	c.chart.Horizontal = new(true)

	return c
}

// YAxis formats the values on the chart's value axis and in its tooltips.
func (c *Chart) YAxis(format schema.NumberFormat) *Chart {
	c.chart.YAxis = &format

	return c
}

// Locale formats the chart's dates and values in locale, a BCP 47 tag,
// rather than the user's. A tag that isn't one, such as vi_VN, fails the
// widget's request with the problem.
func (c *Chart) Locale(locale string) *Chart {
	if err := localize.CheckTag(locale); err != nil {
		c.problems = append(c.problems, fmt.Errorf("the chart's locale: %w", err))
	}
	c.chart.Locale = &locale

	return c
}

// MaxHeight sets the chart's greatest height, in pixels.
func (c *Chart) MaxHeight(pixels int) *Chart {
	c.chart.MaxHeight = new(int64(pixels))

	return c
}

// Collapsible lets the user fold the chart under its heading.
func (c *Chart) Collapsible() *Chart {
	c.chart.Collapsible = new(true)

	return c
}

// Curve sets how a line or area chart joins its points.
func (c *Chart) Curve(curve schema.Curve) *Chart {
	c.chart.Curve = curve

	return c
}

// Filter shows the chart's filter, its options in order, selected picked,
// which the user's pick reloads the chart with; the widget reads it with
// Context.ChartFilter.
func (c *Chart) Filter[V Option[T], T i18n.Words](picked V, options ...V) *Chart {
	filter := &schema.ChartFilter{Value: fmt.Sprint(picked), Options: make([]schema.ChartFilterOption, 0, len(options))}
	c.filterLabels = make([]i18n.Label, 0, len(options))
	for _, option := range options {
		filter.Options = append(filter.Options, schema.ChartFilterOption{Value: fmt.Sprint(option)})
		c.filterLabels = append(c.filterLabels, i18n.LabelOf(option.Label()))
	}
	c.chart.Filter = filter

	return c
}

// EmptyState sets what the chart shows when it has no value.
func (c *Chart) EmptyState(empty *EmptyState) *Chart {
	c.emptyState = empty

	return c
}

// Schema returns the chart as the contract describes it, with its filter's
// and its empty state's labels in the locale of ctx.
func (c *Chart) Schema(ctx context.Context) schema.Chart {
	chart := c.chart
	if chart.Filter != nil {
		filter := *chart.Filter
		filter.Options = slices.Clone(filter.Options)
		for i, label := range c.filterLabels {
			filter.Options[i].Label = label.Message(ctx)
		}
		chart.Filter = &filter
	}
	if chart.Labels == nil {
		chart.Labels = []string{}
	}
	if chart.Datasets == nil {
		chart.Datasets = []schema.ChartDataset{}
	} else {
		chart.Datasets = slices.Clone(chart.Datasets)
		for i, label := range c.datasetLabels {
			chart.Datasets[i].Label = label.Message(ctx)
		}
	}
	if c.emptyState != nil {
		chart.EmptyState = new(c.emptyState.schema(ctx))
	}

	return chart
}

func (*Chart) component() string   { return "ChartWidget" }
func (*Chart) whenVisible() bool   { return true }
func (*Chart) model() reflect.Type { return nil }

func (c *Chart) data(ctx context.Context, run bind.WidgetRun) (any, error) {
	if err := errors.Join(c.problems...); err != nil {
		return nil, err
	}

	chart := c.Schema(ctx)
	chart.IconNodes = icons.Of(chart.EmptyState)
	if err := c.link(ctx, run, &chart); err != nil {
		return nil, err
	}

	return chart, nil
}

func (c *Chart) link(ctx context.Context, run bind.WidgetRun, chart *schema.Chart) error {
	var resources []any
	for _, links := range c.datasetLinks {
		for _, link := range links {
			if link != nil {
				resources = append(resources, link.lists())
			}
		}
	}
	if len(resources) == 0 {
		return nil
	}
	can, err := run.CanList(ctx, resources)
	if err != nil {
		return err
	}
	for i, links := range c.datasetLinks {
		urls := make([]*string, len(links))
		for j, link := range links {
			if link == nil {
				continue
			}
			if can[0] {
				url, err := link.URL(ctx)
				if err != nil {
					return err
				}
				urls[j], chart.Datasets[i].URLs = &url, urls
			}
			can = can[1:]
		}
	}

	return nil
}

// Dataset is a series of a chart's values.
type Dataset struct {
	dataset schema.ChartDataset
	label   i18n.Label
	links   []listLink
}

// NewDataset returns the dataset labelled label, of data, a value for each of
// the chart's labels.
func NewDataset[T i18n.Words](label T, data ...float64) *Dataset {
	return &Dataset{dataset: schema.ChartDataset{Data: data}, label: i18n.LabelOf(label)}
}

// NewPointsDataset returns the dataset labelled label, of a scatter chart's
// points, each x and y.
func NewPointsDataset[T i18n.Words](label T, points ...[2]float64) *Dataset {
	dataset := &Dataset{dataset: schema.ChartDataset{Points: make([]schema.ChartPoint, 0, len(points))}, label: i18n.LabelOf(label)}
	for _, point := range points {
		dataset.dataset.Points = append(dataset.dataset.Points, schema.ChartPoint{X: point[0], Y: point[1]})
	}

	return dataset
}

// NewBubblesDataset returns the dataset labelled label, of a bubble chart's
// bubbles, each x, y and radius.
func NewBubblesDataset[T i18n.Words](label T, bubbles ...[3]float64) *Dataset {
	dataset := &Dataset{dataset: schema.ChartDataset{Points: make([]schema.ChartPoint, 0, len(bubbles))}, label: i18n.LabelOf(label)}
	for _, bubble := range bubbles {
		dataset.dataset.Points = append(dataset.dataset.Points, schema.ChartPoint{X: bubble[0], Y: bubble[1], R: new(bubble[2])})
	}

	return dataset
}

// Color sets the dataset's color.
func (d *Dataset) Color(color schema.Color) *Dataset {
	d.dataset.Color = color

	return d
}

// URLs are the lists of the records behind each value or point, in their
// order, nil for one without a list. The table of values links to those that
// the user may see, for numbers that no Trend or Partition reads, whose
// URLFunc links them.
func (d *Dataset) URLs[M any](urls ...*ListURL[M]) *Dataset {
	links := make([]listLink, len(urls))
	for i, url := range urls {
		links[i] = linkOf(url)
	}

	return d.linked(links)
}

func (d *Dataset) linked(links []listLink) *Dataset {
	d.links = links

	return d
}
