// SPDX-License-Identifier: GPL-2.0
/*
 * V4L2 sensor driver for Samsung S5K4H7 8MP camera sensor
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

#define S5K4H7_MCLK_FREQ		24000000
#define S5K4H7_LINK_FREQ_350MHZ		350000000ULL
#define S5K4H7_DATA_LANES		4
#define S5K4H7_PIXEL_RATE		280000000ULL

#define S5K4H7_REG_CHIP_ID_H		0x0000
#define S5K4H7_REG_CHIP_ID_L		0x0001
#define S5K4H7_CHIP_ID			0x487b

#define S5K4H7_REG_MODE_SELECT		0x0100
#define S5K4H7_MODE_STANDBY		0x00
#define S5K4H7_MODE_STREAMING		0x01

#define S5K4H7_REG_ORIENTATION		0x0101
#define S5K4H7_REG_EXPOSURE_H		0x0202
#define S5K4H7_REG_EXPOSURE_L		0x0203
#define S5K4H7_REG_AGAIN_H		0x0204
#define S5K4H7_REG_AGAIN_L		0x0205
#define S5K4H7_REG_VTS_H		0x0340
#define S5K4H7_REG_VTS_L		0x0341
#define S5K4H7_REG_TEST_PATTERN		0x0601

#define S5K4H7_VTS_MAX			0xffff
#define S5K4H7_EXPOSURE_MIN		4
#define S5K4H7_EXPOSURE_MARGIN		4
#define S5K4H7_AGAIN_MIN		32
#define S5K4H7_AGAIN_MAX		512
#define S5K4H7_AGAIN_DEFAULT		32

#define to_s5k4h7(_sd)			container_of(_sd, struct s5k4h7, sd)

struct s5k4h7_regval {
	u16 reg;
	u8 val;
};

struct s5k4h7_mode {
	u32 width;
	u32 height;
	u32 hts;
	u32 vts;
	const struct s5k4h7_regval *regs;
	unsigned int num_regs;
};

static const s64 s5k4h7_link_freq_menu[] = {
	S5K4H7_LINK_FREQ_350MHZ,
};

static const char * const s5k4h7_test_pattern_menu[] = {
	"Disabled",
	"Solid Colour",
	"Colour Bars",
	"Fade to Grey Colour Bars",
	"PN9",
};

static const char * const s5k4h7_supply_names[] = {
	"avdd",
	"dvdd",
	"dovdd",
};

static const struct s5k4h7_regval s5k4h7_init_regs[] = {
	{ 0x0100, 0x00 },
	{ 0x0b05, 0x01 },
	{ 0x3074, 0x06 },
	{ 0x3075, 0x2f },
	{ 0x308a, 0x20 },
	{ 0x308b, 0x08 },
	{ 0x308c, 0x0b },
	{ 0x3081, 0x07 },
	{ 0x307b, 0x85 },
	{ 0x307a, 0x0a },
	{ 0x3079, 0x0a },
	{ 0x306e, 0x71 },
	{ 0x306f, 0x28 },
	{ 0x301f, 0x20 },
	{ 0x306b, 0x9a },
	{ 0x3091, 0x1f },
	{ 0x30c4, 0x06 },
	{ 0x3200, 0x09 },
	{ 0x306a, 0x79 },
	{ 0x30b0, 0xff },
	{ 0x306d, 0x08 },
	{ 0x3080, 0x00 },
	{ 0x3929, 0x3f },
	{ 0x3084, 0x16 },
	{ 0x3070, 0x0f },
	{ 0x3b45, 0x01 },
	{ 0x30c2, 0x05 },
	{ 0x3069, 0x87 },
	{ 0x3924, 0x7f },
	{ 0x3925, 0xfd },
	{ 0x3c08, 0xff },
	{ 0x3c09, 0xff },
	{ 0x3c31, 0xff },
	{ 0x3c32, 0xff },
};

static const struct s5k4h7_regval s5k4h7_3264x2448_regs[] = {
	{ 0x0136, 0x18 },
	{ 0x0137, 0x00 },
	{ 0x0305, 0x06 },
	{ 0x0306, 0x00 },
	{ 0x0307, 0x8c },
	{ 0x030d, 0x06 },
	{ 0x030e, 0x00 },
	{ 0x030f, 0xaf },
	{ 0x3c1f, 0x00 },
	{ 0x3c17, 0x00 },
	{ 0x3c1c, 0x05 },
	{ 0x3c1d, 0x15 },
	{ 0x0301, 0x04 },
	{ 0x0820, 0x02 },
	{ 0x0821, 0xbc },
	{ 0x0822, 0x00 },
	{ 0x0823, 0x00 },
	{ 0x0112, 0x0a },
	{ 0x0113, 0x0a },
	{ 0x0114, 0x03 },
	{ 0x3906, 0x04 },
	{ 0x0344, 0x00 },
	{ 0x0345, 0x08 },
	{ 0x0346, 0x00 },
	{ 0x0347, 0x08 },
	{ 0x0348, 0x0c },
	{ 0x0349, 0xc7 },
	{ 0x034a, 0x09 },
	{ 0x034b, 0x97 },
	{ 0x034c, 0x0c },
	{ 0x034d, 0xc0 },
	{ 0x034e, 0x09 },
	{ 0x034f, 0x90 },
	{ 0x0900, 0x00 },
	{ 0x0901, 0x00 },
	{ 0x0381, 0x01 },
	{ 0x0383, 0x01 },
	{ 0x0385, 0x01 },
	{ 0x0387, 0x01 },
	{ 0x0101, 0x00 },
	{ 0x0340, 0x09 },
	{ 0x0341, 0xe2 },
	{ 0x0342, 0x0e },
	{ 0x0343, 0x68 },
	{ 0x0200, 0x0d },
	{ 0x0201, 0xd8 },
	{ 0x0202, 0x02 },
	{ 0x0203, 0x08 },
	{ 0x3400, 0x01 },
};

static const struct s5k4h7_regval s5k4h7_1632x1224_regs[] = {
	{ 0x0136, 0x18 },
	{ 0x0137, 0x00 },
	{ 0x0305, 0x06 },
	{ 0x0306, 0x00 },
	{ 0x0307, 0x8c },
	{ 0x030d, 0x06 },
	{ 0x030e, 0x00 },
	{ 0x030f, 0xaf },
	{ 0x3c1f, 0x00 },
	{ 0x3c17, 0x00 },
	{ 0x3c1c, 0x05 },
	{ 0x3c1d, 0x15 },
	{ 0x0301, 0x04 },
	{ 0x0820, 0x02 },
	{ 0x0821, 0xbc },
	{ 0x0822, 0x00 },
	{ 0x0823, 0x00 },
	{ 0x0112, 0x0a },
	{ 0x0113, 0x0a },
	{ 0x0114, 0x03 },
	{ 0x3906, 0x04 },
	{ 0x0344, 0x00 },
	{ 0x0345, 0x08 },
	{ 0x0346, 0x00 },
	{ 0x0347, 0x08 },
	{ 0x0348, 0x0c },
	{ 0x0349, 0xc7 },
	{ 0x034a, 0x09 },
	{ 0x034b, 0x97 },
	{ 0x034c, 0x06 },
	{ 0x034d, 0x60 },
	{ 0x034e, 0x04 },
	{ 0x034f, 0xc8 },
	{ 0x0900, 0x01 },
	{ 0x0901, 0x22 },
	{ 0x0381, 0x01 },
	{ 0x0383, 0x01 },
	{ 0x0385, 0x01 },
	{ 0x0387, 0x03 },
	{ 0x0101, 0x00 },
	{ 0x0340, 0x09 },
	{ 0x0341, 0xe2 },
	{ 0x0342, 0x0e },
	{ 0x0343, 0x68 },
	{ 0x0200, 0x0d },
	{ 0x0201, 0xd8 },
	{ 0x0202, 0x02 },
	{ 0x0203, 0x08 },
	{ 0x3400, 0x01 },
};

static const struct s5k4h7_mode s5k4h7_modes[] = {
	{
		.width = 3264,
		.height = 2448,
		.hts = 3688,
		.vts = 2530,
		.regs = s5k4h7_3264x2448_regs,
		.num_regs = ARRAY_SIZE(s5k4h7_3264x2448_regs),
	},
	{
		.width = 1632,
		.height = 1224,
		.hts = 3688,
		.vts = 2530,
		.regs = s5k4h7_1632x1224_regs,
		.num_regs = ARRAY_SIZE(s5k4h7_1632x1224_regs),
	},
};

static const u32 s5k4h7_mbus_codes[] = {
	MEDIA_BUS_FMT_SGRBG10_1X10,
	MEDIA_BUS_FMT_SRGGB10_1X10,
	MEDIA_BUS_FMT_SBGGR10_1X10,
	MEDIA_BUS_FMT_SGBRG10_1X10,
};

struct s5k4h7 {
	struct device *dev;
	struct regmap *regmap;
	struct clk *mclk;
	struct gpio_desc *reset_gpio;
	struct gpio_desc *vdig_gpio;
	struct regulator_bulk_data supplies[ARRAY_SIZE(s5k4h7_supply_names)];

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

	const struct s5k4h7_mode *mode;
};

static const struct regmap_config s5k4h7_regmap_config = {
	.reg_bits = 16,
	.val_bits = 8,
	.reg_format_endian = REGMAP_ENDIAN_BIG,
	.cache_type = REGCACHE_NONE,
};

static int s5k4h7_write_regs(struct s5k4h7 *s5k4h7,
			     const struct s5k4h7_regval *regs,
			     unsigned int count)
{
	unsigned int i;
	int ret;

	for (i = 0; i < count; i++) {
		ret = regmap_write(s5k4h7->regmap, regs[i].reg, regs[i].val);
		if (ret)
			return ret;
	}

	return 0;
}

static int s5k4h7_write_u16(struct s5k4h7 *s5k4h7, u16 reg, u16 val)
{
	int ret;

	ret = regmap_write(s5k4h7->regmap, reg, val >> 8);
	if (ret)
		return ret;

	return regmap_write(s5k4h7->regmap, reg + 1, val & 0xff);
}

static u32 s5k4h7_get_format_code(struct s5k4h7 *s5k4h7)
{
	unsigned int idx;

	idx = (s5k4h7->hflip->val ? 1 : 0) | (s5k4h7->vflip->val ? 2 : 0);
	return s5k4h7_mbus_codes[idx];
}

static int s5k4h7_power_on(struct device *dev)
{
	struct v4l2_subdev *sd = dev_get_drvdata(dev);
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);
	int ret;

	if (s5k4h7->vdig_gpio)
		gpiod_set_value_cansleep(s5k4h7->vdig_gpio, 1);

	ret = regulator_bulk_enable(ARRAY_SIZE(s5k4h7_supply_names),
				    s5k4h7->supplies);
	if (ret) {
		if (s5k4h7->vdig_gpio)
			gpiod_set_value_cansleep(s5k4h7->vdig_gpio, 0);
		return ret;
	}

	ret = clk_prepare_enable(s5k4h7->mclk);
	if (ret) {
		regulator_bulk_disable(ARRAY_SIZE(s5k4h7_supply_names),
				       s5k4h7->supplies);
		if (s5k4h7->vdig_gpio)
			gpiod_set_value_cansleep(s5k4h7->vdig_gpio, 0);
		return ret;
	}

	usleep_range(1000, 2000);
	gpiod_set_value_cansleep(s5k4h7->reset_gpio, 0);
	usleep_range(5000, 6000);

	return 0;
}

static int s5k4h7_power_off(struct device *dev)
{
	struct v4l2_subdev *sd = dev_get_drvdata(dev);
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);

	gpiod_set_value_cansleep(s5k4h7->reset_gpio, 1);
	clk_disable_unprepare(s5k4h7->mclk);
	regulator_bulk_disable(ARRAY_SIZE(s5k4h7_supply_names),
			       s5k4h7->supplies);
	if (s5k4h7->vdig_gpio)
		gpiod_set_value_cansleep(s5k4h7->vdig_gpio, 0);

	return 0;
}

static int s5k4h7_identify(struct s5k4h7 *s5k4h7)
{
	unsigned int id_h = 0, id_l = 0;
	u16 id;
	int ret;

	ret = regmap_read(s5k4h7->regmap, S5K4H7_REG_CHIP_ID_H, &id_h);
	if (ret)
		return ret;
	ret = regmap_read(s5k4h7->regmap, S5K4H7_REG_CHIP_ID_L, &id_l);
	if (ret)
		return ret;

	id = (id_h << 8) | id_l;
	if (id != S5K4H7_CHIP_ID) {
		dev_err(s5k4h7->dev, "chip id mismatch: 0x%04x != 0x%04x\n",
			S5K4H7_CHIP_ID, id);
		return -ENODEV;
	}

	dev_info(s5k4h7->dev, "detected Samsung S5K4H7 (0x%04x)\n", id);
	return 0;
}

static int s5k4h7_set_ctrl(struct v4l2_ctrl *ctrl)
{
	struct s5k4h7 *s5k4h7 = container_of(ctrl->handler, struct s5k4h7,
					     ctrl_handler);
	int ret = 0;

	if (ctrl->id == V4L2_CID_VBLANK) {
		s64 exp_max = s5k4h7->mode->height + ctrl->val -
			      S5K4H7_EXPOSURE_MARGIN;
		__v4l2_ctrl_modify_range(s5k4h7->exposure, S5K4H7_EXPOSURE_MIN,
					 exp_max, 1,
					 min_t(s64, s5k4h7->exposure->val,
					       exp_max));
	}

	if (!pm_runtime_get_if_in_use(s5k4h7->dev))
		return 0;

	switch (ctrl->id) {
	case V4L2_CID_VBLANK:
		ret = s5k4h7_write_u16(s5k4h7, S5K4H7_REG_VTS_H,
				       s5k4h7->mode->height + ctrl->val);
		break;
	case V4L2_CID_EXPOSURE:
		ret = s5k4h7_write_u16(s5k4h7, S5K4H7_REG_EXPOSURE_H,
				       ctrl->val);
		break;
	case V4L2_CID_ANALOGUE_GAIN:
		ret = s5k4h7_write_u16(s5k4h7, S5K4H7_REG_AGAIN_H, ctrl->val);
		break;
	case V4L2_CID_HFLIP:
	case V4L2_CID_VFLIP:
		ret = regmap_write(s5k4h7->regmap, S5K4H7_REG_ORIENTATION,
				   (s5k4h7->hflip->val ? BIT(0) : 0) |
				   (s5k4h7->vflip->val ? BIT(1) : 0));
		break;
	case V4L2_CID_TEST_PATTERN:
		ret = regmap_write(s5k4h7->regmap, S5K4H7_REG_TEST_PATTERN,
				   ctrl->val);
		break;
	default:
		ret = -EINVAL;
		break;
	}

	pm_runtime_put(s5k4h7->dev);
	return ret;
}

static const struct v4l2_ctrl_ops s5k4h7_ctrl_ops = {
	.s_ctrl = s5k4h7_set_ctrl,
};

static int s5k4h7_init_controls(struct s5k4h7 *s5k4h7)
{
	struct v4l2_ctrl_handler *hdlr = &s5k4h7->ctrl_handler;
	struct v4l2_fwnode_device_properties props;
	const struct s5k4h7_mode *mode = s5k4h7->mode;
	s64 hblank, vblank, exp_max;
	int ret;

	v4l2_ctrl_handler_init(hdlr, 10);

	s5k4h7->link_freq = v4l2_ctrl_new_int_menu(hdlr, &s5k4h7_ctrl_ops,
						   V4L2_CID_LINK_FREQ,
						   ARRAY_SIZE(s5k4h7_link_freq_menu) - 1,
						   0, s5k4h7_link_freq_menu);
	if (s5k4h7->link_freq)
		s5k4h7->link_freq->flags |= V4L2_CTRL_FLAG_READ_ONLY;

	s5k4h7->pixel_rate = v4l2_ctrl_new_std(hdlr, &s5k4h7_ctrl_ops,
					       V4L2_CID_PIXEL_RATE,
					       S5K4H7_PIXEL_RATE,
					       S5K4H7_PIXEL_RATE, 1,
					       S5K4H7_PIXEL_RATE);

	hblank = mode->hts - mode->width;
	s5k4h7->hblank = v4l2_ctrl_new_std(hdlr, &s5k4h7_ctrl_ops,
					   V4L2_CID_HBLANK, hblank, hblank, 1,
					   hblank);
	if (s5k4h7->hblank)
		s5k4h7->hblank->flags |= V4L2_CTRL_FLAG_READ_ONLY;

	vblank = mode->vts - mode->height;
	s5k4h7->vblank = v4l2_ctrl_new_std(hdlr, &s5k4h7_ctrl_ops,
					   V4L2_CID_VBLANK, vblank,
					   S5K4H7_VTS_MAX - mode->height, 1,
					   vblank);

	s5k4h7->again = v4l2_ctrl_new_std(hdlr, &s5k4h7_ctrl_ops,
					  V4L2_CID_ANALOGUE_GAIN,
					  S5K4H7_AGAIN_MIN, S5K4H7_AGAIN_MAX,
					  1, S5K4H7_AGAIN_DEFAULT);

	exp_max = mode->vts - S5K4H7_EXPOSURE_MARGIN;
	s5k4h7->exposure = v4l2_ctrl_new_std(hdlr, &s5k4h7_ctrl_ops,
					     V4L2_CID_EXPOSURE,
					     S5K4H7_EXPOSURE_MIN, exp_max, 1,
					     520);

	v4l2_ctrl_new_std_menu_items(hdlr, &s5k4h7_ctrl_ops,
				     V4L2_CID_TEST_PATTERN,
				     ARRAY_SIZE(s5k4h7_test_pattern_menu) - 1,
				     0, 0, s5k4h7_test_pattern_menu);

	s5k4h7->hflip = v4l2_ctrl_new_std(hdlr, &s5k4h7_ctrl_ops,
					  V4L2_CID_HFLIP, 0, 1, 1, 1);
	if (s5k4h7->hflip)
		s5k4h7->hflip->flags |= V4L2_CTRL_FLAG_MODIFY_LAYOUT;

	s5k4h7->vflip = v4l2_ctrl_new_std(hdlr, &s5k4h7_ctrl_ops,
					  V4L2_CID_VFLIP, 0, 1, 1, 1);
	if (s5k4h7->vflip)
		s5k4h7->vflip->flags |= V4L2_CTRL_FLAG_MODIFY_LAYOUT;

	ret = v4l2_fwnode_device_parse(s5k4h7->dev, &props);
	if (ret)
		goto err_free;

	ret = v4l2_ctrl_new_fwnode_properties(hdlr, &s5k4h7_ctrl_ops, &props);
	if (ret)
		goto err_free;

	if (hdlr->error) {
		ret = hdlr->error;
		goto err_free;
	}

	s5k4h7->sd.ctrl_handler = hdlr;
	return 0;

err_free:
	v4l2_ctrl_handler_free(hdlr);
	return ret;
}

static int s5k4h7_enable_streams(struct v4l2_subdev *sd,
				 struct v4l2_subdev_state *state, u32 pad,
				 u64 streams_mask)
{
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);
	int ret;

	ret = pm_runtime_resume_and_get(s5k4h7->dev);
	if (ret < 0)
		return ret;

	ret = s5k4h7_write_regs(s5k4h7, s5k4h7_init_regs,
				ARRAY_SIZE(s5k4h7_init_regs));
	if (ret)
		goto err_put;

	ret = s5k4h7_write_regs(s5k4h7, s5k4h7->mode->regs,
				s5k4h7->mode->num_regs);
	if (ret)
		goto err_put;

	ret = __v4l2_ctrl_handler_setup(&s5k4h7->ctrl_handler);
	if (ret)
		goto err_put;

	ret = s5k4h7_write_u16(s5k4h7, 0x6028, 0x4000);
	if (ret)
		goto err_put;

	ret = regmap_write(s5k4h7->regmap, S5K4H7_REG_MODE_SELECT,
			   S5K4H7_MODE_STREAMING);
	if (ret)
		goto err_put;

	return 0;

err_put:
	pm_runtime_put(s5k4h7->dev);
	return ret;
}

static int s5k4h7_disable_streams(struct v4l2_subdev *sd,
				  struct v4l2_subdev_state *state, u32 pad,
				  u64 streams_mask)
{
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);
	int ret;

	ret = regmap_write(s5k4h7->regmap, S5K4H7_REG_MODE_SELECT,
			   S5K4H7_MODE_STANDBY);
	pm_runtime_put(s5k4h7->dev);
	return ret;
}

static int s5k4h7_set_pad_format(struct v4l2_subdev *sd,
				 struct v4l2_subdev_state *state,
				 struct v4l2_subdev_format *fmt)
{
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);
	const struct s5k4h7_mode *mode;
	struct v4l2_mbus_framefmt *framefmt;

	mode = v4l2_find_nearest_size(s5k4h7_modes, ARRAY_SIZE(s5k4h7_modes),
				      width, height, fmt->format.width,
				      fmt->format.height);

	fmt->format.width = mode->width;
	fmt->format.height = mode->height;
	fmt->format.code = s5k4h7_get_format_code(s5k4h7);
	fmt->format.field = V4L2_FIELD_NONE;
	fmt->format.colorspace = V4L2_COLORSPACE_RAW;

	framefmt = v4l2_subdev_state_get_format(state, fmt->pad);
	*framefmt = fmt->format;

	if (fmt->which == V4L2_SUBDEV_FORMAT_ACTIVE && s5k4h7->mode != mode) {
		s64 vblank_def, vblank_max;

		s5k4h7->mode = mode;
		__v4l2_ctrl_modify_range(s5k4h7->hblank,
					 mode->hts - mode->width,
					 mode->hts - mode->width, 1,
					 mode->hts - mode->width);
		vblank_def = mode->vts - mode->height;
		vblank_max = S5K4H7_VTS_MAX - mode->height;
		__v4l2_ctrl_modify_range(s5k4h7->vblank, vblank_def,
					 vblank_max, 1, vblank_def);
	}

	return 0;
}

static int s5k4h7_enum_mbus_code(struct v4l2_subdev *sd,
				 struct v4l2_subdev_state *state,
				 struct v4l2_subdev_mbus_code_enum *code)
{
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);

	if (code->index > 0)
		return -EINVAL;

	code->code = s5k4h7_get_format_code(s5k4h7);
	return 0;
}

static int s5k4h7_enum_frame_size(struct v4l2_subdev *sd,
				  struct v4l2_subdev_state *state,
				  struct v4l2_subdev_frame_size_enum *fse)
{
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);

	if (fse->index >= ARRAY_SIZE(s5k4h7_modes))
		return -EINVAL;

	if (fse->code != s5k4h7_get_format_code(s5k4h7))
		return -EINVAL;

	fse->min_width = s5k4h7_modes[fse->index].width;
	fse->max_width = fse->min_width;
	fse->min_height = s5k4h7_modes[fse->index].height;
	fse->max_height = fse->min_height;
	return 0;
}

static int s5k4h7_get_selection(struct v4l2_subdev *sd,
				struct v4l2_subdev_state *state,
				struct v4l2_subdev_selection *sel)
{
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);

	switch (sel->target) {
	case V4L2_SEL_TGT_CROP:
	case V4L2_SEL_TGT_CROP_DEFAULT:
		sel->r.left = 0;
		sel->r.top = 0;
		sel->r.width = s5k4h7->mode->width;
		sel->r.height = s5k4h7->mode->height;
		return 0;
	case V4L2_SEL_TGT_CROP_BOUNDS:
	case V4L2_SEL_TGT_NATIVE_SIZE:
		sel->r.left = 0;
		sel->r.top = 0;
		sel->r.width = 3264;
		sel->r.height = 2448;
		return 0;
	default:
		return -EINVAL;
	}
}

static int s5k4h7_init_state(struct v4l2_subdev *sd,
			     struct v4l2_subdev_state *state)
{
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);
	struct v4l2_subdev_format fmt = {
		.which = V4L2_SUBDEV_FORMAT_TRY,
		.pad = 0,
		.format = {
			.width = s5k4h7->mode->width,
			.height = s5k4h7->mode->height,
		},
	};

	return s5k4h7_set_pad_format(sd, state, &fmt);
}

static const struct v4l2_subdev_video_ops s5k4h7_video_ops = {
	.s_stream = v4l2_subdev_s_stream_helper,
};

static const struct v4l2_subdev_pad_ops s5k4h7_pad_ops = {
	.set_fmt = s5k4h7_set_pad_format,
	.get_fmt = v4l2_subdev_get_fmt,
	.get_selection = s5k4h7_get_selection,
	.enum_mbus_code = s5k4h7_enum_mbus_code,
	.enum_frame_size = s5k4h7_enum_frame_size,
	.enable_streams = s5k4h7_enable_streams,
	.disable_streams = s5k4h7_disable_streams,
};

static const struct v4l2_subdev_ops s5k4h7_subdev_ops = {
	.video = &s5k4h7_video_ops,
	.pad = &s5k4h7_pad_ops,
};

static const struct v4l2_subdev_internal_ops s5k4h7_internal_ops = {
	.init_state = s5k4h7_init_state,
};

static const struct media_entity_operations s5k4h7_entity_ops = {
	.link_validate = v4l2_subdev_link_validate,
};

static int s5k4h7_probe(struct i2c_client *client)
{
	struct device *dev = &client->dev;
	struct s5k4h7 *s5k4h7;
	unsigned long rate;
	unsigned int i;
	int ret;

	s5k4h7 = devm_kzalloc(dev, sizeof(*s5k4h7), GFP_KERNEL);
	if (!s5k4h7)
		return -ENOMEM;

	s5k4h7->dev = dev;
	s5k4h7->mode = &s5k4h7_modes[0];
	v4l2_i2c_subdev_init(&s5k4h7->sd, client, &s5k4h7_subdev_ops);

	s5k4h7->regmap = devm_regmap_init_i2c(client, &s5k4h7_regmap_config);
	if (IS_ERR(s5k4h7->regmap))
		return dev_err_probe(dev, PTR_ERR(s5k4h7->regmap),
				     "failed to init regmap\n");

	s5k4h7->mclk = devm_clk_get(dev, NULL);
	if (IS_ERR(s5k4h7->mclk))
		return dev_err_probe(dev, PTR_ERR(s5k4h7->mclk),
				     "failed to get mclk\n");

	ret = clk_set_rate(s5k4h7->mclk, S5K4H7_MCLK_FREQ);
	if (ret)
		return dev_err_probe(dev, ret, "failed to set mclk rate\n");

	rate = clk_get_rate(s5k4h7->mclk);
	if (rate != S5K4H7_MCLK_FREQ)
		dev_warn(dev, "mclk rate %lu != %u\n", rate, S5K4H7_MCLK_FREQ);

	s5k4h7->reset_gpio = devm_gpiod_get_optional(dev, "reset",
						     GPIOD_OUT_HIGH);
	if (IS_ERR(s5k4h7->reset_gpio))
		return dev_err_probe(dev, PTR_ERR(s5k4h7->reset_gpio),
				     "failed to get reset gpio\n");

	s5k4h7->vdig_gpio = devm_gpiod_get_optional(dev, "vdig",
						    GPIOD_OUT_LOW);
	if (IS_ERR(s5k4h7->vdig_gpio))
		return dev_err_probe(dev, PTR_ERR(s5k4h7->vdig_gpio),
				     "failed to get vdig gpio\n");

	for (i = 0; i < ARRAY_SIZE(s5k4h7_supply_names); i++)
		s5k4h7->supplies[i].supply = s5k4h7_supply_names[i];

	ret = devm_regulator_bulk_get(dev, ARRAY_SIZE(s5k4h7_supply_names),
				      s5k4h7->supplies);
	if (ret)
		return dev_err_probe(dev, ret, "failed to get regulators\n");

	ret = s5k4h7_power_on(dev);
	if (ret)
		return ret;

	ret = s5k4h7_identify(s5k4h7);
	if (ret)
		goto err_power_off;

	ret = s5k4h7_init_controls(s5k4h7);
	if (ret)
		goto err_power_off;

	s5k4h7->sd.state_lock = s5k4h7->ctrl_handler.lock;
	s5k4h7->sd.internal_ops = &s5k4h7_internal_ops;
	s5k4h7->sd.flags |= V4L2_SUBDEV_FL_HAS_DEVNODE;
	s5k4h7->sd.entity.ops = &s5k4h7_entity_ops;
	s5k4h7->sd.entity.function = MEDIA_ENT_F_CAM_SENSOR;
	s5k4h7->pad.flags = MEDIA_PAD_FL_SOURCE;

	ret = media_entity_pads_init(&s5k4h7->sd.entity, 1, &s5k4h7->pad);
	if (ret)
		goto err_ctrl_free;

	ret = v4l2_subdev_init_finalize(&s5k4h7->sd);
	if (ret < 0)
		goto err_entity_cleanup;

	pm_runtime_set_active(dev);
	pm_runtime_enable(dev);

	ret = v4l2_async_register_subdev_sensor(&s5k4h7->sd);
	if (ret < 0)
		goto err_subdev_cleanup;

	pm_runtime_set_autosuspend_delay(dev, 1000);
	pm_runtime_use_autosuspend(dev);
	pm_runtime_idle(dev);

	return 0;

err_subdev_cleanup:
	v4l2_subdev_cleanup(&s5k4h7->sd);
	pm_runtime_disable(dev);
	pm_runtime_set_suspended(dev);
err_entity_cleanup:
	media_entity_cleanup(&s5k4h7->sd.entity);
err_ctrl_free:
	v4l2_ctrl_handler_free(&s5k4h7->ctrl_handler);
err_power_off:
	s5k4h7_power_off(dev);
	return ret;
}

static void s5k4h7_remove(struct i2c_client *client)
{
	struct v4l2_subdev *sd = i2c_get_clientdata(client);
	struct s5k4h7 *s5k4h7 = to_s5k4h7(sd);

	v4l2_async_unregister_subdev(sd);
	v4l2_subdev_cleanup(sd);
	media_entity_cleanup(&sd->entity);
	v4l2_ctrl_handler_free(sd->ctrl_handler);
	pm_runtime_disable(s5k4h7->dev);

	if (!pm_runtime_status_suspended(s5k4h7->dev)) {
		s5k4h7_power_off(s5k4h7->dev);
		pm_runtime_set_suspended(s5k4h7->dev);
	}
}

static const struct dev_pm_ops s5k4h7_pm_ops = {
	SET_RUNTIME_PM_OPS(s5k4h7_power_off, s5k4h7_power_on, NULL)
};

static const struct of_device_id s5k4h7_of_match[] = {
	{ .compatible = "samsung,s5k4h7" },
	{ /* sentinel */ }
};
MODULE_DEVICE_TABLE(of, s5k4h7_of_match);

static struct i2c_driver s5k4h7_i2c_driver = {
	.driver = {
		.name = "s5k4h7",
		.pm = &s5k4h7_pm_ops,
		.of_match_table = s5k4h7_of_match,
	},
	.probe = s5k4h7_probe,
	.remove = s5k4h7_remove,
};
module_i2c_driver(s5k4h7_i2c_driver);

MODULE_DESCRIPTION("Samsung S5K4H7 8MP camera sensor driver");
MODULE_LICENSE("GPL");
