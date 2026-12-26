// SPDX-License-Identifier: GPL-2.0
/*
 * V4L2 sensor driver for GalaxyCore GC5025 5MP camera sensor
 * Register tables extracted from Nokia 2.1 (E2M) stock camera library.
 */

#include <linux/clk.h>
#include <linux/delay.h>
#include <linux/gpio/consumer.h>
#include <linux/i2c.h>
#include <linux/module.h>
#include <linux/pm_runtime.h>
#include <linux/regmap.h>
#include <linux/regulator/consumer.h>
#include <media/v4l2-ctrls.h>
#include <media/v4l2-device.h>
#include <media/v4l2-fwnode.h>

#define GC5025_MCLK_FREQ		24000000
#define GC5025_LINK_FREQ_432MHZ		432000000ULL
#define GC5025_DATA_LANES		2
#define GC5025_PIXEL_RATE		172800000ULL

#define GC5025_REG_CHIP_ID_H		0xf0
#define GC5025_REG_CHIP_ID_L		0xf1
#define GC5025_CHIP_ID			0x5025

#define GC5025_REG_PAGE_SELECT		0xfe
#define GC5025_REG_EXPOSURE_H		0x03
#define GC5025_REG_EXPOSURE_L		0x04
#define GC5025_REG_VB_H			0x07
#define GC5025_REG_VB_L			0x08
#define GC5025_REG_ORIENTATION		0x17
#define GC5025_REG_STREAM_CTRL		0x3f
#define GC5025_REG_TEST_PATTERN		0x8c
#define GC5025_REG_AGAIN		0xb6

#define GC5025_WIDTH			2592
#define GC5025_HEIGHT			1944
#define GC5025_HTS			2880
#define GC5025_VTS_DEFAULT		2000
#define GC5025_VTS_MAX			0x3fff
#define GC5025_EXPOSURE_MIN		4
#define GC5025_EXPOSURE_MARGIN		4
#define GC5025_AGAIN_MAX		15

#define to_gc5025(_sd)			container_of(_sd, struct gc5025, sd)

struct gc5025_regval {
	u8 reg;
	u8 val;
};

static const s64 gc5025_link_freq_menu[] = {
	GC5025_LINK_FREQ_432MHZ,
};

static const char * const gc5025_test_pattern_menu[] = {
	"Disabled",
	"Color Bar",
};

static const char * const gc5025_supply_names[] = {
	"dovdd",
	"dvdd",
	"avdd",
};

static const struct gc5025_regval gc5025_init_regs[] = {
	{ 0xfe, 0x00 },
	{ 0xfe, 0x00 },
	{ 0xfe, 0x00 },
	{ 0xf7, 0x01 },
	{ 0xf8, 0x11 },
	{ 0xf9, 0x00 },
	{ 0xfa, 0xa0 },
	{ 0xfc, 0x2a },
	{ 0xfe, 0x03 },
	{ 0x01, 0x07 },
	{ 0xfc, 0x2e },
	{ 0xfe, 0x00 },
	{ 0x88, 0x03 },
	{ 0x03, 0x07 },
	{ 0x04, 0x08 },
	{ 0x05, 0x02 },
	{ 0x06, 0x58 },
	{ 0x08, 0x20 },
	{ 0x0a, 0x1c },
	{ 0x0c, 0x04 },
	{ 0x0d, 0x07 },
	{ 0x0e, 0x9c },
	{ 0x0f, 0x0a },
	{ 0x10, 0x30 },
	{ 0x17, 0xc3 },
	{ 0x18, 0x02 },
	{ 0x19, 0x17 },
	{ 0x1a, 0x1a },
	{ 0x1e, 0x90 },
	{ 0x1f, 0xb0 },
	{ 0x20, 0x2b },
	{ 0x21, 0x2b },
	{ 0x26, 0x2b },
	{ 0x25, 0xc1 },
	{ 0x27, 0x64 },
	{ 0x28, 0x00 },
	{ 0x29, 0x3f },
	{ 0x2b, 0x80 },
	{ 0x30, 0x11 },
	{ 0x31, 0x20 },
	{ 0x32, 0xa0 },
	{ 0x33, 0x00 },
	{ 0x34, 0x55 },
	{ 0x3a, 0x00 },
	{ 0x3b, 0x00 },
	{ 0x81, 0x60 },
	{ 0xcb, 0x02 },
	{ 0xcd, 0x2d },
	{ 0xcf, 0x50 },
	{ 0xd0, 0xb3 },
	{ 0xd1, 0x18 },
	{ 0xd9, 0xaa },
	{ 0xdc, 0x03 },
	{ 0xdd, 0xaa },
	{ 0xe0, 0x00 },
	{ 0xe1, 0x0a },
	{ 0xe3, 0x2a },
	{ 0xe4, 0xa0 },
	{ 0xe5, 0x06 },
	{ 0xe6, 0x10 },
	{ 0xe7, 0xc2 },
	{ 0xfe, 0x10 },
	{ 0xfe, 0x00 },
	{ 0xfe, 0x10 },
	{ 0xfe, 0x00 },
	{ 0x1c, 0x2c },
	{ 0x2f, 0x4d },
	{ 0x38, 0x04 },
	{ 0x39, 0x02 },
	{ 0x3c, 0x08 },
	{ 0x3d, 0x0f },
	{ 0xd3, 0xc4 },
	{ 0x43, 0x08 },
	{ 0x1d, 0x00 },
	{ 0x80, 0x10 },
	{ 0x89, 0x03 },
	{ 0xfe, 0x01 },
	{ 0x88, 0xf7 },
	{ 0x8a, 0x03 },
	{ 0x8e, 0xc7 },
	{ 0xfe, 0x00 },
	{ 0x40, 0x22 },
	{ 0x41, 0x28 },
	{ 0x42, 0x04 },
	{ 0x4e, 0x0f },
	{ 0x4f, 0xf0 },
	{ 0x67, 0x0c },
	{ 0xae, 0x40 },
	{ 0xaf, 0x04 },
	{ 0x60, 0x00 },
	{ 0x61, 0x80 },
	{ 0xb0, 0x58 },
	{ 0xb1, 0x01 },
	{ 0xb2, 0x00 },
	{ 0xb6, 0x00 },
	{ 0x91, 0x00 },
	{ 0x92, 0x02 },
	{ 0x94, 0x0d },
	{ 0xfe, 0x03 },
	{ 0x02, 0x03 },
	{ 0x03, 0x8e },
	{ 0x06, 0x80 },
	{ 0x15, 0x00 },
	{ 0x16, 0x09 },
	{ 0x18, 0x0a },
	{ 0x21, 0x10 },
	{ 0x22, 0x05 },
	{ 0x23, 0x20 },
	{ 0x24, 0x02 },
	{ 0x25, 0x20 },
	{ 0x26, 0x08 },
	{ 0x29, 0x06 },
	{ 0x2a, 0x0a },
	{ 0x2b, 0x08 },
	{ 0xfe, 0x00 },
};

static const u32 gc5025_mbus_codes[] = {
	MEDIA_BUS_FMT_SRGGB10_1X10,
	MEDIA_BUS_FMT_SGRBG10_1X10,
	MEDIA_BUS_FMT_SGBRG10_1X10,
	MEDIA_BUS_FMT_SBGGR10_1X10,
};

struct gc5025 {
	struct device *dev;
	struct regmap *regmap;
	struct clk *mclk;
	struct gpio_desc *reset_gpio;
	struct gpio_desc *pwdn_gpio;
	struct regulator_bulk_data supplies[ARRAY_SIZE(gc5025_supply_names)];

	struct v4l2_subdev sd;
	struct media_pad pad;

	struct v4l2_ctrl_handler ctrl_handler;
	struct v4l2_ctrl *link_freq;
	struct v4l2_ctrl *pixel_rate;
	struct v4l2_ctrl *hblank;
	struct v4l2_ctrl *vblank;
	struct v4l2_ctrl *exposure;
	struct v4l2_ctrl *again;
	struct v4l2_ctrl *hflip;
	struct v4l2_ctrl *vflip;
};

static const struct regmap_config gc5025_regmap_config = {
	.reg_bits = 8,
	.val_bits = 8,
	.cache_type = REGCACHE_NONE,
};

static int gc5025_write_regs(struct gc5025 *gc5025,
			     const struct gc5025_regval *regs,
			     unsigned int count)
{
	unsigned int i;
	int ret;

	for (i = 0; i < count; i++) {
		ret = regmap_write(gc5025->regmap, regs[i].reg, regs[i].val);
		if (ret)
			return ret;
	}

	return 0;
}

static u32 gc5025_get_format_code(struct gc5025 *gc5025)
{
	unsigned int idx;

	idx = (gc5025->hflip->val ? 1 : 0) | (gc5025->vflip->val ? 2 : 0);
	return gc5025_mbus_codes[idx];
}

static int gc5025_power_on(struct device *dev)
{
	struct v4l2_subdev *sd = dev_get_drvdata(dev);
	struct gc5025 *gc5025 = to_gc5025(sd);
	int ret;

	ret = regulator_bulk_enable(ARRAY_SIZE(gc5025_supply_names),
				    gc5025->supplies);
	if (ret)
		return ret;

	ret = clk_prepare_enable(gc5025->mclk);
	if (ret) {
		regulator_bulk_disable(ARRAY_SIZE(gc5025_supply_names),
				       gc5025->supplies);
		return ret;
	}

	usleep_range(1000, 1500);
	gpiod_set_value_cansleep(gc5025->pwdn_gpio, 0);
	usleep_range(1000, 1500);
	gpiod_set_value_cansleep(gc5025->reset_gpio, 0);
	usleep_range(2000, 3000);

	return 0;
}

static int gc5025_power_off(struct device *dev)
{
	struct v4l2_subdev *sd = dev_get_drvdata(dev);
	struct gc5025 *gc5025 = to_gc5025(sd);

	gpiod_set_value_cansleep(gc5025->reset_gpio, 1);
	gpiod_set_value_cansleep(gc5025->pwdn_gpio, 1);
	clk_disable_unprepare(gc5025->mclk);
	regulator_bulk_disable(ARRAY_SIZE(gc5025_supply_names),
			       gc5025->supplies);

	return 0;
}

static int gc5025_identify(struct gc5025 *gc5025)
{
	unsigned int id_h = 0, id_l = 0;
	u16 id;
	int ret;

	ret = regmap_read(gc5025->regmap, GC5025_REG_CHIP_ID_H, &id_h);
	if (ret)
		return ret;
	ret = regmap_read(gc5025->regmap, GC5025_REG_CHIP_ID_L, &id_l);
	if (ret)
		return ret;

	id = (id_h << 8) | id_l;
	if (id != GC5025_CHIP_ID) {
		dev_err(gc5025->dev, "chip id mismatch: 0x%04x != 0x%04x\n",
			GC5025_CHIP_ID, id);
		return -ENODEV;
	}

	dev_info(gc5025->dev, "detected GalaxyCore GC5025 (0x%04x)\n", id);
	return 0;
}

static int gc5025_set_ctrl(struct v4l2_ctrl *ctrl)
{
	struct gc5025 *gc5025 = container_of(ctrl->handler, struct gc5025,
					     ctrl_handler);
	int ret = 0;

	if (ctrl->id == V4L2_CID_VBLANK) {
		s64 exp_max = GC5025_HEIGHT + ctrl->val -
			      GC5025_EXPOSURE_MARGIN;
		__v4l2_ctrl_modify_range(gc5025->exposure, GC5025_EXPOSURE_MIN,
					 exp_max, 1,
					 min_t(s64, gc5025->exposure->val,
					       exp_max));
	}

	if (!pm_runtime_get_if_in_use(gc5025->dev))
		return 0;

	ret = regmap_write(gc5025->regmap, GC5025_REG_PAGE_SELECT, 0x00);
	if (ret)
		goto out_put;

	switch (ctrl->id) {
	case V4L2_CID_VBLANK: {
		u32 vb = (GC5025_HEIGHT + ctrl->val > GC5025_HEIGHT + 24) ?
			 (ctrl->val - 24) : 0;
		ret = regmap_write(gc5025->regmap, GC5025_REG_VB_H,
				   (vb >> 8) & 0x1f);
		if (!ret)
			ret = regmap_write(gc5025->regmap, GC5025_REG_VB_L,
					   vb & 0xff);
		break;
	}
	case V4L2_CID_EXPOSURE:
		ret = regmap_write(gc5025->regmap, GC5025_REG_EXPOSURE_H,
				   (ctrl->val >> 8) & 0x3f);
		if (!ret)
			ret = regmap_write(gc5025->regmap, GC5025_REG_EXPOSURE_L,
					   ctrl->val & 0xff);
		break;
	case V4L2_CID_ANALOGUE_GAIN:
		ret = regmap_write(gc5025->regmap, GC5025_REG_AGAIN,
				   ctrl->val & 0x0f);
		break;
	case V4L2_CID_HFLIP:
	case V4L2_CID_VFLIP:
		ret = regmap_write(gc5025->regmap, GC5025_REG_ORIENTATION,
				   0xc0 |
				   (gc5025->hflip->val ? BIT(0) : 0) |
				   (gc5025->vflip->val ? BIT(1) : 0));
		break;
	case V4L2_CID_TEST_PATTERN:
		ret = regmap_write(gc5025->regmap, GC5025_REG_TEST_PATTERN,
				   ctrl->val ? 0x01 : 0x00);
		break;
	default:
		ret = -EINVAL;
		break;
	}

out_put:
	pm_runtime_put(gc5025->dev);
	return ret;
}

static const struct v4l2_ctrl_ops gc5025_ctrl_ops = {
	.s_ctrl = gc5025_set_ctrl,
};

static int gc5025_init_controls(struct gc5025 *gc5025)
{
	struct v4l2_ctrl_handler *hdlr = &gc5025->ctrl_handler;
	struct v4l2_fwnode_device_properties props;
	s64 hblank, vblank, exp_max;
	int ret;

	v4l2_ctrl_handler_init(hdlr, 10);

	gc5025->link_freq = v4l2_ctrl_new_int_menu(hdlr, &gc5025_ctrl_ops,
						   V4L2_CID_LINK_FREQ,
						   ARRAY_SIZE(gc5025_link_freq_menu) - 1,
						   0, gc5025_link_freq_menu);
	if (gc5025->link_freq)
		gc5025->link_freq->flags |= V4L2_CTRL_FLAG_READ_ONLY;

	gc5025->pixel_rate = v4l2_ctrl_new_std(hdlr, &gc5025_ctrl_ops,
					       V4L2_CID_PIXEL_RATE,
					       GC5025_PIXEL_RATE,
					       GC5025_PIXEL_RATE, 1,
					       GC5025_PIXEL_RATE);

	hblank = GC5025_HTS - GC5025_WIDTH;
	gc5025->hblank = v4l2_ctrl_new_std(hdlr, &gc5025_ctrl_ops,
					   V4L2_CID_HBLANK, hblank, hblank, 1,
					   hblank);
	if (gc5025->hblank)
		gc5025->hblank->flags |= V4L2_CTRL_FLAG_READ_ONLY;

	vblank = GC5025_VTS_DEFAULT - GC5025_HEIGHT;
	gc5025->vblank = v4l2_ctrl_new_std(hdlr, &gc5025_ctrl_ops,
					   V4L2_CID_VBLANK, vblank,
					   GC5025_VTS_MAX - GC5025_HEIGHT, 1,
					   vblank);

	gc5025->again = v4l2_ctrl_new_std(hdlr, &gc5025_ctrl_ops,
					  V4L2_CID_ANALOGUE_GAIN, 0,
					  GC5025_AGAIN_MAX, 1, 0);

	exp_max = GC5025_VTS_DEFAULT - GC5025_EXPOSURE_MARGIN;
	gc5025->exposure = v4l2_ctrl_new_std(hdlr, &gc5025_ctrl_ops,
					     V4L2_CID_EXPOSURE,
					     GC5025_EXPOSURE_MIN, exp_max, 1,
					     1800);

	v4l2_ctrl_new_std_menu_items(hdlr, &gc5025_ctrl_ops,
				     V4L2_CID_TEST_PATTERN,
				     ARRAY_SIZE(gc5025_test_pattern_menu) - 1,
				     0, 0, gc5025_test_pattern_menu);

	gc5025->hflip = v4l2_ctrl_new_std(hdlr, &gc5025_ctrl_ops,
					  V4L2_CID_HFLIP, 0, 1, 1, 1);
	if (gc5025->hflip)
		gc5025->hflip->flags |= V4L2_CTRL_FLAG_MODIFY_LAYOUT;

	gc5025->vflip = v4l2_ctrl_new_std(hdlr, &gc5025_ctrl_ops,
					  V4L2_CID_VFLIP, 0, 1, 1, 1);
	if (gc5025->vflip)
		gc5025->vflip->flags |= V4L2_CTRL_FLAG_MODIFY_LAYOUT;

	ret = v4l2_fwnode_device_parse(gc5025->dev, &props);
	if (ret)
		goto err_free;

	ret = v4l2_ctrl_new_fwnode_properties(hdlr, &gc5025_ctrl_ops, &props);
	if (ret)
		goto err_free;

	if (hdlr->error) {
		ret = hdlr->error;
		goto err_free;
	}

	gc5025->sd.ctrl_handler = hdlr;
	return 0;

err_free:
	v4l2_ctrl_handler_free(hdlr);
	return ret;
}

static int gc5025_enable_streams(struct v4l2_subdev *sd,
				 struct v4l2_subdev_state *state, u32 pad,
				 u64 streams_mask)
{
	struct gc5025 *gc5025 = to_gc5025(sd);
	int ret;

	ret = pm_runtime_resume_and_get(gc5025->dev);
	if (ret < 0)
		return ret;

	ret = gc5025_write_regs(gc5025, gc5025_init_regs,
				ARRAY_SIZE(gc5025_init_regs));
	if (ret)
		goto err_put;

	ret = __v4l2_ctrl_handler_setup(&gc5025->ctrl_handler);
	if (ret)
		goto err_put;

	ret = regmap_write(gc5025->regmap, GC5025_REG_PAGE_SELECT, 0x00);
	if (!ret)
		ret = regmap_write(gc5025->regmap, GC5025_REG_STREAM_CTRL, 0x91);
	if (ret)
		goto err_put;

	return 0;

err_put:
	pm_runtime_put(gc5025->dev);
	return ret;
}

static int gc5025_disable_streams(struct v4l2_subdev *sd,
				  struct v4l2_subdev_state *state, u32 pad,
				  u64 streams_mask)
{
	struct gc5025 *gc5025 = to_gc5025(sd);
	int ret;

	ret = regmap_write(gc5025->regmap, GC5025_REG_PAGE_SELECT, 0x00);
	if (!ret)
		ret = regmap_write(gc5025->regmap, GC5025_REG_STREAM_CTRL, 0x01);
	pm_runtime_put(gc5025->dev);
	return ret;
}

static int gc5025_set_pad_format(struct v4l2_subdev *sd,
				 struct v4l2_subdev_state *state,
				 struct v4l2_subdev_format *fmt)
{
	struct gc5025 *gc5025 = to_gc5025(sd);
	struct v4l2_mbus_framefmt *framefmt;

	fmt->format.width = GC5025_WIDTH;
	fmt->format.height = GC5025_HEIGHT;
	fmt->format.code = gc5025_get_format_code(gc5025);
	fmt->format.field = V4L2_FIELD_NONE;
	fmt->format.colorspace = V4L2_COLORSPACE_RAW;

	framefmt = v4l2_subdev_state_get_format(state, fmt->pad);
	*framefmt = fmt->format;
	return 0;
}

static int gc5025_enum_mbus_code(struct v4l2_subdev *sd,
				 struct v4l2_subdev_state *state,
				 struct v4l2_subdev_mbus_code_enum *code)
{
	struct gc5025 *gc5025 = to_gc5025(sd);

	if (code->index > 0)
		return -EINVAL;

	code->code = gc5025_get_format_code(gc5025);
	return 0;
}

static int gc5025_enum_frame_size(struct v4l2_subdev *sd,
				  struct v4l2_subdev_state *state,
				  struct v4l2_subdev_frame_size_enum *fse)
{
	struct gc5025 *gc5025 = to_gc5025(sd);

	if (fse->index > 0)
		return -EINVAL;

	if (fse->code != gc5025_get_format_code(gc5025))
		return -EINVAL;

	fse->min_width = GC5025_WIDTH;
	fse->max_width = GC5025_WIDTH;
	fse->min_height = GC5025_HEIGHT;
	fse->max_height = GC5025_HEIGHT;
	return 0;
}

static int gc5025_get_selection(struct v4l2_subdev *sd,
				struct v4l2_subdev_state *state,
				struct v4l2_subdev_selection *sel)
{
	switch (sel->target) {
	case V4L2_SEL_TGT_CROP:
	case V4L2_SEL_TGT_CROP_DEFAULT:
	case V4L2_SEL_TGT_CROP_BOUNDS:
	case V4L2_SEL_TGT_NATIVE_SIZE:
		sel->r.left = 0;
		sel->r.top = 0;
		sel->r.width = GC5025_WIDTH;
		sel->r.height = GC5025_HEIGHT;
		return 0;
	default:
		return -EINVAL;
	}
}

static int gc5025_init_state(struct v4l2_subdev *sd,
			     struct v4l2_subdev_state *state)
{
	struct v4l2_subdev_format fmt = {
		.which = V4L2_SUBDEV_FORMAT_TRY,
		.pad = 0,
		.format = {
			.width = GC5025_WIDTH,
			.height = GC5025_HEIGHT,
		},
	};

	return gc5025_set_pad_format(sd, state, &fmt);
}

static const struct v4l2_subdev_video_ops gc5025_video_ops = {
	.s_stream = v4l2_subdev_s_stream_helper,
};

static const struct v4l2_subdev_pad_ops gc5025_pad_ops = {
	.set_fmt = gc5025_set_pad_format,
	.get_fmt = v4l2_subdev_get_fmt,
	.get_selection = gc5025_get_selection,
	.enum_mbus_code = gc5025_enum_mbus_code,
	.enum_frame_size = gc5025_enum_frame_size,
	.enable_streams = gc5025_enable_streams,
	.disable_streams = gc5025_disable_streams,
};

static const struct v4l2_subdev_ops gc5025_subdev_ops = {
	.video = &gc5025_video_ops,
	.pad = &gc5025_pad_ops,
};

static const struct v4l2_subdev_internal_ops gc5025_internal_ops = {
	.init_state = gc5025_init_state,
};

static const struct media_entity_operations gc5025_entity_ops = {
	.link_validate = v4l2_subdev_link_validate,
};

static int gc5025_probe(struct i2c_client *client)
{
	struct device *dev = &client->dev;
	struct gc5025 *gc5025;
	unsigned long rate;
	unsigned int i;
	int ret;

	gc5025 = devm_kzalloc(dev, sizeof(*gc5025), GFP_KERNEL);
	if (!gc5025)
		return -ENOMEM;

	gc5025->dev = dev;
	v4l2_i2c_subdev_init(&gc5025->sd, client, &gc5025_subdev_ops);

	gc5025->regmap = devm_regmap_init_i2c(client, &gc5025_regmap_config);
	if (IS_ERR(gc5025->regmap))
		return dev_err_probe(dev, PTR_ERR(gc5025->regmap),
				     "failed to init regmap\n");

	gc5025->mclk = devm_clk_get(dev, NULL);
	if (IS_ERR(gc5025->mclk))
		return dev_err_probe(dev, PTR_ERR(gc5025->mclk),
				     "failed to get mclk\n");

	ret = clk_set_rate(gc5025->mclk, GC5025_MCLK_FREQ);
	if (ret)
		return dev_err_probe(dev, ret, "failed to set mclk rate\n");

	rate = clk_get_rate(gc5025->mclk);
	if (rate != GC5025_MCLK_FREQ)
		dev_warn(dev, "mclk rate %lu != %u\n", rate, GC5025_MCLK_FREQ);

	gc5025->reset_gpio = devm_gpiod_get_optional(dev, "reset",
						     GPIOD_OUT_HIGH);
	if (IS_ERR(gc5025->reset_gpio))
		return dev_err_probe(dev, PTR_ERR(gc5025->reset_gpio),
				     "failed to get reset gpio\n");

	gc5025->pwdn_gpio = devm_gpiod_get_optional(dev, "pwdn",
						    GPIOD_OUT_HIGH);
	if (IS_ERR(gc5025->pwdn_gpio))
		return dev_err_probe(dev, PTR_ERR(gc5025->pwdn_gpio),
				     "failed to get pwdn gpio\n");

	for (i = 0; i < ARRAY_SIZE(gc5025_supply_names); i++)
		gc5025->supplies[i].supply = gc5025_supply_names[i];

	ret = devm_regulator_bulk_get(dev, ARRAY_SIZE(gc5025_supply_names),
				      gc5025->supplies);
	if (ret)
		return dev_err_probe(dev, ret, "failed to get regulators\n");

	ret = gc5025_power_on(dev);
	if (ret)
		return ret;

	ret = gc5025_identify(gc5025);
	if (ret)
		goto err_power_off;

	ret = gc5025_init_controls(gc5025);
	if (ret)
		goto err_power_off;

	gc5025->sd.state_lock = gc5025->ctrl_handler.lock;
	gc5025->sd.internal_ops = &gc5025_internal_ops;
	gc5025->sd.flags |= V4L2_SUBDEV_FL_HAS_DEVNODE;
	gc5025->sd.entity.ops = &gc5025_entity_ops;
	gc5025->sd.entity.function = MEDIA_ENT_F_CAM_SENSOR;
	gc5025->pad.flags = MEDIA_PAD_FL_SOURCE;

	ret = media_entity_pads_init(&gc5025->sd.entity, 1, &gc5025->pad);
	if (ret)
		goto err_ctrl_free;

	ret = v4l2_subdev_init_finalize(&gc5025->sd);
	if (ret < 0)
		goto err_entity_cleanup;

	pm_runtime_set_active(dev);
	pm_runtime_enable(dev);

	ret = v4l2_async_register_subdev_sensor(&gc5025->sd);
	if (ret < 0)
		goto err_subdev_cleanup;

	pm_runtime_set_autosuspend_delay(dev, 1000);
	pm_runtime_use_autosuspend(dev);
	pm_runtime_idle(dev);

	return 0;

err_subdev_cleanup:
	v4l2_subdev_cleanup(&gc5025->sd);
	pm_runtime_disable(dev);
	pm_runtime_set_suspended(dev);
err_entity_cleanup:
	media_entity_cleanup(&gc5025->sd.entity);
err_ctrl_free:
	v4l2_ctrl_handler_free(&gc5025->ctrl_handler);
err_power_off:
	gc5025_power_off(dev);
	return ret;
}

static void gc5025_remove(struct i2c_client *client)
{
	struct v4l2_subdev *sd = i2c_get_clientdata(client);
	struct gc5025 *gc5025 = to_gc5025(sd);

	v4l2_async_unregister_subdev(sd);
	v4l2_subdev_cleanup(sd);
	media_entity_cleanup(&sd->entity);
	v4l2_ctrl_handler_free(sd->ctrl_handler);
	pm_runtime_disable(gc5025->dev);

	if (!pm_runtime_status_suspended(gc5025->dev)) {
		gc5025_power_off(gc5025->dev);
		pm_runtime_set_suspended(gc5025->dev);
	}
}

static const struct dev_pm_ops gc5025_pm_ops = {
	SET_RUNTIME_PM_OPS(gc5025_power_off, gc5025_power_on, NULL)
};

static const struct of_device_id gc5025_of_match[] = {
	{ .compatible = "galaxycore,gc5025" },
	{ /* sentinel */ }
};
MODULE_DEVICE_TABLE(of, gc5025_of_match);

static struct i2c_driver gc5025_i2c_driver = {
	.driver = {
		.name = "gc5025",
		.pm = &gc5025_pm_ops,
		.of_match_table = gc5025_of_match,
	},
	.probe = gc5025_probe,
	.remove = gc5025_remove,
};
module_i2c_driver(gc5025_i2c_driver);

MODULE_DESCRIPTION("GalaxyCore GC5025 5MP camera sensor driver");
MODULE_LICENSE("GPL");
