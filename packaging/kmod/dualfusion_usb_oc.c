// SPDX-License-Identifier: GPL-2.0
/* DualSense HID interrupt scheduling on hosts that use the endpoint descriptor. */
#include <linux/module.h>
#include <linux/pm_runtime.h>
#include <linux/usb.h>

static bool overclock = true;
static bool ready;

static bool dualsense(struct usb_device *udev)
{
	return le16_to_cpu(udev->descriptor.idVendor) == 0x054c &&
	       le16_to_cpu(udev->descriptor.idProduct) == 0x0ce6;
}

/* No ID table: only claim the interface for the duration of SET_INTERFACE.
 * USB core requires a bound owner and no outstanding URBs for this call.
 */
static void oc_disconnect(struct usb_interface *intf)
{
}

static struct usb_driver oc_driver = {
	.name = KBUILD_MODNAME,
	.no_dynamic_id = 1,
	.disconnect = oc_disconnect,
};

static int set_interval(struct usb_device *udev, struct usb_interface *intf,
			u8 interval)
{
	struct usb_interface_descriptor *cur = &intf->cur_altsetting->desc;
	struct device *dev = &intf->dev;
	bool bound = dev->driver != NULL;
	int i, j, ret;

	if (cur->bInterfaceClass != USB_CLASS_HID)
		return 0;
	if (bound && strcmp(dev->driver->name, "usbhid"))
		return 0;

	/* Quiesce usbhid before xHCI drops the old endpoint rings. */
	if (bound)
		device_release_driver(dev);
	ret = usb_driver_claim_interface(&oc_driver, intf, NULL);
	if (!ret) {
		for (i = 0; i < intf->num_altsetting; i++) {
			struct usb_host_interface *alt = &intf->altsetting[i];

			if (alt->desc.bInterfaceClass != USB_CLASS_HID)
				continue;
			for (j = 0; j < alt->desc.bNumEndpoints; j++) {
				struct usb_host_endpoint *ep = &alt->endpoint[j];

				if (usb_endpoint_xfer_int(&ep->desc))
					ep->desc.bInterval = interval;
			}
		}
		ret = usb_set_interface(udev, cur->bInterfaceNumber,
					cur->bAlternateSetting);
		usb_driver_release_interface(&oc_driver, intf);
	}
	if (bound) {
		int attached = device_attach(dev);

		if (attached <= 0)
			return attached ?: -ENODEV;
	}
	return ret;
}

/* USB_DEVICE_ADD runs under the device lock, after configuration. */
static int apply_locked(struct usb_device *udev)
{
	struct usb_host_config *config = udev->actconfig;
	bool enabled = READ_ONCE(overclock);
	u8 interval;
	int i, ret;

	if (!config)
		return 0;
	interval = udev->speed >= USB_SPEED_HIGH ? (enabled ? 4 : 6) :
						   (enabled ? 1 : 4);
	ret = pm_runtime_resume_and_get(&udev->dev);
	if (ret < 0)
		return ret;
	for (i = 0; i < config->desc.bNumInterfaces; i++) {
		ret = set_interval(udev, config->interface[i], interval);
		if (ret)
			break;
	}
	pm_runtime_put(&udev->dev);
	return ret;
}

static int update_device(struct usb_device *udev, void *data)
{
	int *error = data;
	int ret;

	if (!dualsense(udev))
		return 0;
	usb_lock_device(udev);
	ret = apply_locked(udev);
	usb_unlock_device(udev);
	if (ret)
		*error = ret;
	return 0;
}

static int param_set_overclock(const char *val, const struct kernel_param *kp)
{
	bool enabled;
	int ret = kstrtobool(val, &enabled);

	if (ret)
		return ret;
	WRITE_ONCE(overclock, enabled);
	/* modprobe parses its arguments before module_init registers oc_driver. */
	if (ready)
		usb_for_each_dev(&ret, update_device);
	return ret;
}

static const struct kernel_param_ops oc_ops = {
	.set = param_set_overclock,
	.get = param_get_bool,
};
module_param_cb(overclock, &oc_ops, &overclock, 0644);
MODULE_PARM_DESC(overclock, "Use 1 ms rather than 4 ms DualSense HID polling");

static int oc_notify(struct notifier_block *nb, unsigned long event, void *data)
{
	struct usb_device *udev = data;

	if (event == USB_DEVICE_ADD && dualsense(udev)) {
		int ret = apply_locked(udev);

		if (ret)
			dev_warn(&udev->dev, "DualSense interval update failed: %d\n", ret);
	}
	return NOTIFY_DONE;
}

static struct notifier_block oc_notifier = {
	.notifier_call = oc_notify,
};

static int __init oc_init(void)
{
	int ret = usb_register(&oc_driver);

	if (ret)
		return ret;
	usb_register_notify(&oc_notifier);
	ready = true;
	usb_for_each_dev(&ret, update_device);
	if (ret)
		pr_warn("dualfusion_usb_oc: interval update failed: %d\n", ret);
	return 0;
}

static void __exit oc_exit(void)
{
	usb_unregister_notify(&oc_notifier);
	usb_deregister(&oc_driver);
}

module_init(oc_init);
module_exit(oc_exit);
MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("Sony DualSense USB HID interrupt interval control");
